//! Change one quantity on Lia's last monitor, not the currently open source.
//! The classifier proposes a field. A matching field name, a valid quantity,
//! and the original board are all required before rebuilding a sketch.
use super::super::tokens;
use super::{
    Answer, Context, INTERVAL, Monitor, OnceLock, Parsed, Quantity, Router, Unit, clarify, has,
    number, quantities, read_band,
};

const CORPUS: &str = include_str!("../../../../training/revisions.tsv");
const WHICH: &str = "Which setting? Try: change the sample interval to 25 ms, or change the report interval to 1 second.";
const SINGLE: &str = "Change just one setting at a time. Give both limits together for the alarm.";
const NO_PLAN: &str = "Start with a monitor first. For example: sample analog every 20 ms, average 4 samples and report every 500 ms.";

pub(in crate::tutor::coach) fn predict(phrase: &str) -> (&'static str, f64) {
    static FITTED: OnceLock<Router> = OnceLock::new();
    FITTED.get_or_init(|| Router::fit(CORPUS)).predict(phrase)
}

// An explicit reference to a previous proposal is different from a fresh question.
// In particular, 'set a pixel', 'what does a timer do?' and 'read this error'
// must not modify an earlier monitor.
fn refers(words: &[String], active: bool) -> bool {
    if has(
        words,
        &[
            "why",
            "what",
            "where",
            "explain",
            "tutorial",
            "lesson",
            "help",
            "debug",
            "example",
            "fresh",
            "library",
            "sketch",
            "error",
            "pinout",
            "debugger",
            "breakpoint",
            "function",
            "syntax",
            "compiler",
        ],
    ) {
        return false;
    }
    if has(words, &["fresh", "new", "another"]) && has(words, &["project", "program", "monitor"]) {
        return false;
    }
    let field = has(
        words,
        &[
            "report",
            "reports",
            "reporting",
            "log",
            "logging",
            "print",
            "printing",
            "output",
            "serial",
            "sample",
            "samples",
            "sampling",
            "period",
            "readings",
            "mean",
            "average",
            "averaging",
            "window",
            "filter",
            "debounce",
            "settling",
            "thresholds",
            "limits",
            "hysteresis",
            "heartbeat",
            "interval",
            "rate",
            "faster",
            "slower",
            "it",
            "that",
            "those",
            "both",
            "them",
            "timer",
            "color",
            "threshold",
            "blink",
            "toggle",
            "lamp",
        ],
    );
    let explicit = has(
        words,
        &[
            "change", "revise", "adjust", "replace", "modify", "update", "increase", "decrease",
            "keep", "instead", "same", "only",
        ],
    );
    let lead = words
        .iter()
        .find(|s| !matches!(s.as_str(), "please" | "can" | "you" | "could" | "just"));
    let continuation = lead.is_some_and(|s| {
        matches!(
            s.as_str(),
            "now" | "make" | "use" | "set" | "switch" | "instead" | "also"
        )
    });
    let standalone = has(
        words,
        &[
            "adc",
            "analog",
            "knob",
            "potentiometer",
            "neopixel",
            "pixel",
            "dht11",
            "dht22",
            "ina219",
            "websocket",
            "hexadecimal",
            "binary",
        ],
    );
    if standalone && !explicit && !has(words, &["now"]) {
        return false;
    }
    // With no previous proposal, intercept an explicit revision only. An ordinary
    // initial request, including a long, self-contained project, still goes to Ask.
    let modifier = explicit || has(words, &["now"]);
    if !active
        && !has(
            words,
            &[
                "window",
                "sampling",
                "rate",
                "report",
                "reporting",
                "interval",
                "debounce",
                "thresholds",
                "period",
                "limits",
            ],
        )
    {
        return false;
    }
    if active
        && explicit
        && words.iter().any(|w| {
            w.starts_with("esp32") || w.starts_with("rp2") || w.starts_with("stm32") || w == "pico"
        })
    {
        return true;
    }
    if !active {
        let named_edit = has(
            words,
            &[
                "change", "revise", "adjust", "modify", "instead", "increase", "decrease",
            ],
        );
        return named_edit
            && field
            && !standalone
            && !has(
                words,
                &[
                    "nonblocking",
                    "without",
                    "blink",
                    "led",
                    "lamp",
                    "button",
                    "color",
                ],
            );
    }
    let time_named = has(
        words,
        &[
            "samples",
            "readings",
            "window",
            "debounce",
            "report",
            "sample",
            "sampling",
            "interval",
            "heartbeat",
            "thresholds",
            "limits",
        ],
    );
    (field && (explicit || continuation))
        || (modifier && !standalone && !quantities(words).is_empty())
        || (time_named && words.len() <= 5 && !quantities(words).is_empty())
}

// Strong explicit names constrain the learned intent. A classification alone
// is never a reason to erase another job or to pick an unnamed clock.
fn field(words: &[String], prediction: (&'static str, f64)) -> Parsed<&'static str> {
    let contains = |set: &[&str]| has(words, set);
    let window = contains(&[
        "window",
        "averaging",
        "rolling",
        "smoothing",
        "count",
        "samples",
        "readings",
        "measurements",
    ]) || words.iter().any(|s| s.ends_with("-sample"));
    let band = contains(&[
        "band",
        "threshold",
        "thresholds",
        "limits",
        "deadband",
        "above",
        "below",
        "hysteresis",
    ]);
    let report = contains(&[
        "report",
        "reports",
        "reporting",
        "print",
        "printing",
        "log",
        "logging",
        "serial",
        "readout",
        "printout",
        "output",
    ]);
    let debounce = contains(&[
        "debounce",
        "debouncing",
        "bounce",
        "chatter",
        "settling",
        "stability",
        "settle",
        "stable",
    ]);
    let sample = contains(&["sampling", "acquisition", "polling"])
        || (contains(&["sample", "read", "poll", "acquire", "capture"]) && !window);
    let light = contains(&["toggle", "blink", "blinking", "heartbeat", "flash"])
        || (!band && contains(&["led", "lamp", "indicator", "light"]));
    let mut options = [
        ("band", band),
        ("report", report),
        ("window", window),
        ("sample", sample),
        ("debounce", debounce),
        ("light", light),
    ]
    .into_iter()
    .filter_map(|(label, present)| present.then_some(label));
    let first = options.next();
    if options.next().is_some() {
        return Err(SINGLE);
    }
    let (suggested, score) = prediction;
    if let Some(target) = first {
        return Ok(target);
    }
    // For less direct wording accept a confident suggestion only when related
    // domain evidence is present. No number is inferred by the model.
    if score >= 0.20
        && match suggested {
            "report" => contains(&["display", "displayed", "emit", "result", "printed"]),
            "sample" => contains(&[
                "conversion",
                "conversions",
                "sensor",
                "measurement",
                "input",
            ]),
            "window" => contains(&["mean", "average", "filter", "values", "recent", "points"]),
            "light" => contains(&["pulse", "flashing", "toggling"]),
            "debounce" => contains(&["contacts", "contact", "pushbutton"]),
            _ => false,
        }
    {
        Ok(suggested)
    } else {
        Err(WHICH)
    }
}

fn edit_word(token: &str) -> bool {
    const EDIT: &str = "the a an to for at of my your now just only please can we you could it this that its use change make set revise adjust replace update modify instead";
    EDIT.split_ascii_whitespace().any(|w| w == token)
}

// Account for every word of a revision. A window is a sample count, never a
// duration, a weight, or a request to apply a different filter sometimes.
fn window_size(words: &[String]) -> Parsed<usize> {
    const SIZE: &str =
        "Which fixed window? Give a whole number from 1 to 128 samples, without extra conditions.";
    const NAMES: &str = "average averaging mean moving rolling smoothing smooth smoothed filter window length size count number samples readings values measurements points latest last recent";
    let mut size = None;
    for word in words {
        let raw = word.strip_suffix("-sample").unwrap_or(word);
        if let Some(n) = number(raw) {
            if matches!(raw, "once" | "twice")
                || !(1..=128).contains(&n)
                || size.replace(n).is_some()
            {
                return Err(SIZE);
            }
        } else if !edit_word(word) && !NAMES.split_ascii_whitespace().any(|w| w == word) {
            return Err(SIZE);
        }
    }
    size.map(|n| n as usize).ok_or(SIZE)
}

// The two clauses must each explicitly bind one output state and one
// comparison to a voltage. No trailing operation or unconsumed qualifier.
fn alarm_edit(words: &[String], values: &[Quantity]) -> Parsed<super::Band> {
    const GUIDE: &str = "Which two limits? Use just the LED states, directions and voltages, for example: on above 2.2 V and off below 1.8 V.";
    const PREFIX: &str = "both two threshold thresholds limits levels band hysteresis alarm cutoffs voltages deadband voltage";
    if values.len() != 2 {
        return Err(GUIDE);
    }
    let mut first = 0;
    for q in values {
        if !matches!(q.unit, Unit::V | Unit::Mv) || q.start < first {
            return Err(GUIDE);
        }
        let mut clause = words[first..q.start].iter().map(String::as_str).peekable();
        if first == 0 {
            while clause
                .next_if(|w| edit_word(w) || PREFIX.split_ascii_whitespace().any(|s| s == *w))
                .is_some()
            {}
        } else {
            clause.next_if_eq(&"and");
        }
        clause.next_if(|w| matches!(*w, "turn" | "switch"));
        clause.next_if_eq(&"the");
        clause.next_if(|w| matches!(*w, "led" | "lamp" | "indicator" | "light"));
        if !matches!(clause.next(), Some("on" | "off"))
            || !matches!(clause.next(), Some("above" | "below"))
            || clause.next().is_some()
        {
            return Err(GUIDE);
        }
        first = q.end;
    }
    if !words[first..]
        .iter()
        .all(|w| matches!(w.as_str(), "please" | "instead" | "now"))
    {
        return Err(GUIDE);
    }
    read_band(words, values)
}

fn clock_term(token: &str) -> bool {
    const EDIT: &str = "every each interval rate period time timer duration frequency";
    const FIELD: &str = "sample read sampling acquisition polling poll capture acquire reading input sensor measurement conversion conversions report reports reporting print printing printout log logging output readout serial display displayed emit result printed light lamp led indicator heartbeat toggle toggling blink blinking flash flashing pulse button switch pushbutton debounce debouncing settle settling stable stability bounce chatter contact contacts";
    edit_word(token)
        || EDIT
            .split_ascii_whitespace()
            .chain(FIELD.split_ascii_whitespace())
            .any(|w| w == token)
}

fn revised(
    prior: Monitor,
    words: &[String],
    prediction: (&'static str, f64),
) -> Parsed<(Monitor, String)> {
    if has(
        words,
        &[
            "gpio",
            "pin",
            "pico",
            "spi",
            "i2c",
            "relay",
            "serial2",
            "mqtt",
            "server",
            "socket",
            "websocket",
            "wifi",
            "bluetooth",
            "sleep",
            "color",
            "colour",
            "battery",
            "sd",
            "csv",
            "file",
            "connect",
            "connection",
            "reset",
            "rgb",
            "red",
            "green",
            "blue",
            "neopixel",
            "motor",
            "pwm",
            "median",
            "exponential",
            "ema",
            "rms",
            "offboard",
            "board",
            "khz",
            "minute",
            "minutes",
            "hours",
            "hour",
            "dht22",
            "dht11",
        ],
    ) || words.iter().any(|s| {
        s.starts_with("gpio")
            || s.starts_with("esp32")
            || s.starts_with("rp2")
            || s.starts_with("stm32")
    }) {
        return Err(
            "Keep this proposal on its original board and analog input. For another pin, device or algorithm, describe a fresh project.",
        );
    }
    if has(
        words,
        &[
            "disable",
            "cancel",
            "remove",
            "not",
            "never",
            "without",
            "stop",
            "don't",
            "don",
            "except",
            "pause",
            "resume",
            "restart",
            "double",
            "half",
            "halve",
            "less",
            "more",
            "by",
            "either",
            "or",
            "between",
            "from",
            "unless",
            "until",
            "least",
            "most",
            "if",
            "when",
            "whenever",
            "depending",
            "minimum",
            "maximum",
            "under",
            "over",
            "about",
            "after",
            "before",
        ],
    ) {
        return Err(
            "Give the new absolute setting, not a relative change. The previous proposal is unchanged.",
        );
    }
    if has(words, &["voltages", "cutoffs", "thresholds", "limits"]) && quantities(words).is_empty()
    {
        return Err(
            "Which two voltage limits? Include units and say when to turn the LED on and off.",
        );
    }
    if has(words, &["both", "all", "them"]) && !has(words, &["limits", "thresholds"]) {
        return Err(SINGLE);
    }
    let target = field(words, prediction)?;
    let amounts = quantities(words);
    let mut plan = prior;
    let unused_number = words.iter().enumerate().any(|(i, w)| {
        (number(w).is_some() || w.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == '-'))
            && !amounts.iter().any(|q| (q.start..q.end).contains(&i))
    });
    if target != "window" && unused_number {
        return Err(SINGLE);
    }
    let extra_button =
        has(words, &["button", "switch", "pushbutton"]) && !matches!(target, "debounce" | "band");
    if extra_button || target != "band" && has(words, &["and", "plus", "then", "also", "while"]) {
        return Err(SINGLE);
    }
    let summary = match target {
        "window" => {
            let value = window_size(words)?;
            plan.window = value;
            format!("Window: {} to {value} samples.", prior.window)
        }
        "band" => {
            let old = prior.band.ok_or("There is no threshold alarm on this monitor. For an alarm, start a new monitor with both limits. A heartbeat cannot share the same LED.")?;
            if !amounts.iter().all(|q| matches!(q.unit, Unit::V | Unit::Mv))
                || has(words, &["button", "press", "toggle", "blink"])
            {
                return Err(SINGLE);
            }
            let band = alarm_edit(words, &amounts)?;
            plan.band = Some(band);
            format!(
                "Limits: {} and {} mV to {} and {} mV. On {} the {} limit.",
                old.low,
                old.high,
                band.low,
                band.high,
                if band.above_on { "above" } else { "below" },
                if band.above_on { "upper" } else { "lower" }
            )
        }
        _ => {
            let [value] = amounts.as_slice() else {
                return Err(WHICH);
            };
            // Closed vocabulary for a clock edit. A new qualifier must not
            // disappear just because one field and one value look familiar.
            if words
                .iter()
                .enumerate()
                .any(|(i, word)| !(value.start..value.end).contains(&i) && !clock_term(word))
            {
                return Err(
                    "Which single timer and absolute interval? I cannot apply extra conditions.",
                );
            }
            let Quantity { unit, .. } = *value;
            if target == "debounce" && unit == Unit::Hz {
                return Err("Give a debounce time, not a frequency.");
            }
            let cycles = target == "light" && !has(words, &["toggle", "toggling"]);
            let us = value.micros(cycles)?;
            if us % 1000 != 0 {
                return Err(INTERVAL);
            }
            let ms = us / 1000;
            let (label, before) = match target {
                "sample" => {
                    plan.sample = ms;
                    ("Sample", Some(prior.sample))
                }
                "report" => {
                    plan.report = Some(ms);
                    ("Report", prior.report)
                }
                "light" => {
                    if prior.band.is_some() {
                        return Err(
                            "The alarm already controls this LED. Choose a different output for a heartbeat.",
                        );
                    }
                    if prior.light.is_none() {
                        return Err(
                            "There is no heartbeat to retime. Start a project with a sample and a toggle interval.",
                        );
                    }
                    plan.light = Some(ms);
                    ("Toggle", prior.light)
                }
                "debounce" => {
                    if prior.debounce.is_none() {
                        return Err(
                            "This monitor has no button. Which input and action should be added?",
                        );
                    }
                    plan.debounce = Some(ms);
                    ("Debounce", prior.debounce)
                }
                _ => return Err(WHICH),
            };
            let old = before.map_or_else(|| "every sample".to_owned(), |m| format!("{m} ms"));
            format!("{label}: {old} to {ms} ms.")
        }
    };
    if plan == prior {
        return Err("That is already the active setting. Which value should change?");
    }
    Ok((plan, summary))
}

// Exactly one missing slot may cross one turn. Nothing here contains a
// transcript, source text, a learned guess, or a reference to the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::tutor) enum Pending {
    Which(u32),
    HowLong(Clock),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::tutor) enum Clock {
    Sample,
    Report,
    Toggle,
    Debounce,
}

impl Clock {
    const ALL: [Self; 4] = [Self::Sample, Self::Report, Self::Toggle, Self::Debounce];

    fn label(self) -> &'static str {
        match self {
            Self::Sample => "Sample",
            Self::Report => "Report",
            Self::Toggle => "LED toggle",
            Self::Debounce => "Debounce",
        }
    }

    fn active(self, plan: Monitor) -> bool {
        match self {
            Self::Sample => true,
            Self::Report => plan.report.is_some(),
            Self::Toggle => plan.light.is_some() && plan.band.is_none(),
            Self::Debounce => plan.debounce.is_some(),
        }
    }

    // A short answer must be just a name. Don't silently drop a negation,
    // another field, an unrecognized command or an unsupported device.
    fn named(words: &[String]) -> Option<Self> {
        let names: Vec<_> = words
            .iter()
            .map(String::as_str)
            .filter(|s| {
                !matches!(
                    *s,
                    "the"
                        | "please"
                        | "my"
                        | "can"
                        | "you"
                        | "could"
                        | "only"
                        | "just"
                        | "change"
                        | "adjust"
                        | "set"
                        | "use"
                        | "another"
                        | "different"
                        | "now"
                        | "interval"
                        | "period"
                        | "time"
                        | "timer"
                        | "for"
                        | "rate"
                        | "instead"
                        | "modify"
                        | "update"
                        | "a"
                        | "new"
                )
            })
            .collect();
        match names.as_slice() {
            ["sample" | "sampling" | "acquisition" | "polling"] => Some(Self::Sample),
            ["report" | "reporting" | "log" | "logging" | "print" | "printing" | "printout"] => {
                Some(Self::Report)
            }
            ["toggle" | "heartbeat"] | ["led" | "lamp" | "light", "toggle"] => Some(Self::Toggle),
            ["debounce" | "debouncing"] | ["button" | "switch", "debounce"] => Some(Self::Debounce),
            _ => None,
        }
    }
}

// Use a narrower language for split requests than for full proposals. In
// particular, never carry an Hz value between a cycle and a toggle, accept a
// rounded time or silently remove a slash, sign or comma during tokenization.
fn lone_time(words: &[String]) -> Option<u32> {
    let amounts = quantities(words);
    let [q] = amounts.as_slice() else {
        return None;
    };
    if !matches!(q.unit, Unit::Us | Unit::Ms | Unit::Sec)
        || words.iter().enumerate().any(|(i, w)| {
            !(q.start..q.end).contains(&i)
                && !matches!(
                    w.as_str(),
                    "now"
                        | "change"
                        | "make"
                        | "set"
                        | "use"
                        | "adjust"
                        | "modify"
                        | "update"
                        | "please"
                        | "can"
                        | "you"
                        | "could"
                        | "we"
                        | "just"
                        | "only"
                        | "it"
                        | "that"
                        | "the"
                        | "to"
                        | "instead"
                        | "interval"
                        | "period"
                        | "timer"
                        | "every"
                )
        })
    {
        return None;
    }
    let us = q.micros(false).ok()?;
    (us % 1000 == 0).then_some(us / 1000)
}

fn retry(plan: Monitor, reason: &str, pending: Option<Pending>) -> Answer {
    let mut reply = clarify(reason);
    reply.text = crate::tutor::said("coach-retry").to_owned();
    reply.voice = Some("ask/coach-retry".into());
    reply.monitor = Some(plan);
    reply.pending = pending;
    if let Some(value) = pending {
        match value {
            Pending::Which(ms) => {
                reply.title = "Which setting?".into();
                reply.also = format!("Use {ms} ms for which timer?");
                for clock in Clock::ALL {
                    if clock.active(plan) {
                        let name = clock.label();
                        reply.related.push((name.into(), name.into()));
                    }
                }
            }
            Pending::HowLong(clock) => {
                reply.title = format!("{} interval?", clock.label());
                reply.also = format!(
                    "How long for {}? Give a time in ms or seconds.",
                    clock.label()
                );
            }
        }
        reply.related.push(("Cancel".into(), "Cancel".into()));
    }
    reply
}

// Classifier confidence is not permission to edit. Only a complementary
// pair of explicitly supplied slots can resolve the previous question.
fn complete(previous: Pending, choice: Pending) -> Option<(Clock, u32)> {
    match (previous, choice) {
        (Pending::Which(ms), Pending::HowLong(clock))
        | (Pending::HowLong(clock), Pending::Which(ms)) => Some((clock, ms)),
        _ => None,
    }
}

pub(in crate::tutor) fn revise(
    question: &str,
    cx: &Context<'_>,
    previous: Option<&Answer>,
) -> Option<Answer> {
    let words = tokens(question);
    let plan = previous.and_then(|reply| reply.monitor);
    let waiting = previous.and_then(|reply| reply.pending);
    let ordinary = refers(&words, plan.is_some());
    let clean = question.trim().trim_end_matches(['?', '!', '.']);
    let simple = clean.chars().all(|c| {
        c.is_ascii_alphanumeric() || c.is_ascii_whitespace() || matches!(c, '.' | 'μ' | 'µ')
    }) && !clean.contains("..");
    let choice = if plan.is_some() && simple {
        lone_time(&words)
            .map(Pending::Which)
            .or_else(|| Clock::named(&words).map(Pending::HowLong))
    } else {
        None
    };
    let cancel = waiting.is_some()
        && matches!(
            clean.to_ascii_lowercase().as_str(),
            "cancel" | "never mind" | "nevermind" | "no change" | "keep it"
        );
    let partial = waiting.is_some()
        && words.len() <= 6
        && !has(
            &words,
            &[
                "what", "explain", "where", "why", "how", "help", "lesson", "error",
            ],
        )
        && (has(
            &words,
            &[
                "yes", "no", "both", "either", "neither", "not", "or", "and", "same", "faster",
                "slower", "other", "one", "button", "led", "lamp", "light", "clock", "retry",
            ],
        ) || words.first().is_some_and(|s| {
            number(s).is_some() || s.starts_with(|c: char| c.is_ascii_digit() || c == '-')
        }));
    if !ordinary && choice.is_none() && !partial && !cancel {
        return None;
    }
    let Some(prior) = plan else {
        return Some(clarify(NO_PLAN));
    };
    if cx.board.id != prior.board_id || cx.lesson.is_some() || !cx.board.can_build() {
        return Some(clarify(NO_PLAN));
    }
    if cancel {
        return Some(retry(
            prior,
            "Cancelled. Your previous plan is unchanged.",
            None,
        ));
    }
    // A sign or comparison can disappear during tokenization. Never turn a
    // relative edit, alternative, tolerance or unparsed expression into a time.
    if clean.contains("..")
        || clean.contains("--")
        || clean.chars().any(|c| {
            !(c.is_ascii_alphanumeric()
                || c.is_ascii_whitespace()
                || matches!(c, 'μ' | 'µ' | '-' | '.' | ',' | ':'))
        })
    {
        return Some(retry(
            prior,
            "Give one absolute value with units, not an expression or range.",
            None,
        ));
    }
    let request = if let Some(slot) = choice {
        if let Pending::HowLong(clock) = slot {
            if !clock.active(prior) {
                return Some(retry(
                    prior,
                    "That timer is not active. Give a complete request to add a task.",
                    None,
                ));
            }
        }
        let Some((clock, ms)) = waiting.and_then(|old| complete(old, slot)) else {
            return Some(retry(prior, WHICH, Some(slot)));
        };
        // Run the same validator and emitter as the explicit single-turn edit.
        tokens(&format!("{} {ms} ms", clock.label()))
    } else if partial && !ordinary {
        return Some(retry(prior, WHICH, None));
    } else {
        words
    };
    // Speak about the revised field, not the previous job. The exact numbers
    // remain in the visible change note, never guessed by the recording.
    let result = revised(prior, &request, predict(question)).and_then(|(next, summary)| {
        let mut answer = next.emit(cx)?;
        let key = if prior.sample != next.sample {
            "coach-retime"
        } else if prior.report != next.report {
            "coach-reprint"
        } else if prior.window != next.window {
            "coach-resize"
        } else if prior.light != next.light {
            "coach-relight"
        } else if prior.band != next.band {
            "coach-reband"
        } else {
            "coach-restable"
        };
        answer.title = "Revised monitor".into();
        answer.text = crate::tutor::said(key).to_owned();
        answer.voice = Some(format!("ask/{key}"));
        answer.change = Some(summary);
        Ok(answer)
    });
    Some(result.unwrap_or_else(|message| retry(prior, message, None)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{boards, tutor};

    const SIMPLE: &str =
        "Sample analog every 40 ms and toggle the LED every 800 ms while checking a button.";
    const COMPLEX: &str = "Average 4 analog samples every 20 ms. Switch the LED on above 2.4 V and off below 1.7 V. Report the average every 500 ms. Use the button to pause and resume.";
    const PROFILE: &str = "esp32-c3-supermini";

    fn follow(sentence: &str, profile: &str, previous: Option<&Answer>) -> Answer {
        tutor::ask_next(
            sentence,
            tutor::Context {
                board: boards::find(profile).unwrap(),
                source: "// STUDENT_ONLY: never copy any part of the active file",
                help: None,
                lesson: None,
                problem: None,
            },
            previous,
        )
    }

    fn next(prior: &Answer, sentence: &str) -> Answer {
        follow(sentence, PROFILE, Some(prior))
    }

    #[test]
    fn both_orders_and_units_require_an_explicit_active_timer() {
        for (prompt, targets) in [
            (
                COMPLEX,
                [Some("Sample"), Some("Report"), None, Some("Debounce")],
            ),
            (
                SIMPLE,
                [Some("Sample"), None, Some("LED toggle"), Some("Debounce")],
            ),
        ] {
            let original = follow(prompt, PROFILE, None);
            let plan = original.monitor.unwrap();
            for ms in [
                1, 2, 9, 37, 100, 127, 250, 999, 1000, 1001, 4096, 65_537, 4_294_967,
            ] {
                for duration in [
                    format!("Change it to {ms} ms"),
                    format!("{}us", ms * 1000),
                    format!("{}.{:03} seconds", ms / 1000, ms % 1000),
                ] {
                    let which = next(&original, &duration);
                    assert_eq!(which.pending, Some(Pending::Which(ms)), "{duration}");
                    let buttons: Vec<_> = which
                        .related
                        .iter()
                        .map(|(a, b)| {
                            assert_eq!(a, b);
                            a.as_str()
                        })
                        .collect();
                    assert_eq!(
                        buttons,
                        targets
                            .into_iter()
                            .flatten()
                            .chain(["Cancel"])
                            .collect::<Vec<_>>()
                    );
                    assert!(which.practice.is_none() && which.more.is_empty() && !which.put);
                    assert_eq!(which.monitor, Some(plan));
                    for (index, clock) in Clock::ALL.into_iter().enumerate() {
                        let by_name = next(&original, clock.label());
                        let second = next(&which, clock.label());
                        if targets[index].is_none() {
                            assert!(second.practice.is_none() && second.pending.is_none());
                            assert_eq!(second.monitor, Some(plan));
                            assert!(by_name.pending.is_none());
                            continue;
                        }
                        assert!(by_name.practice.is_none());
                        assert_eq!(by_name.pending, Some(Pending::HowLong(clock)));
                        let by_time = next(&by_name, &duration);
                        let mut expected = plan;
                        match clock {
                            Clock::Sample => expected.sample = ms,
                            Clock::Report => expected.report = Some(ms),
                            Clock::Toggle => expected.light = Some(ms),
                            Clock::Debounce => expected.debounce = Some(ms),
                        }
                        assert_eq!(second.monitor, Some(expected), "{duration}: {clock:?}");
                        assert_eq!(by_time.monitor, Some(expected));
                        assert_eq!(by_time.practice, second.practice);
                        assert_eq!(by_time.change, second.change);
                        assert!(second.practice.is_some() && second.pending.is_none());
                    }
                }
            }
        }
    }

    #[test]
    fn split_requests_cannot_carry_unsafe_or_stale_values() {
        let original = follow(COMPLEX, PROFILE, None);
        let timed = next(&original, "Change it to 123 ms");
        let named = next(&original, "Change just the reporting interval");
        let cancel = next(&timed, "Cancel");
        assert_eq!(cancel.monitor, original.monitor);
        assert!(cancel.pending.is_none() && cancel.change.is_none() && cancel.practice.is_none());
        assert!(next(&cancel, "Report").practice.is_none());
        let replaced = next(&timed, "Use 41 ms instead");
        assert!(
            next(&replaced, "Sample")
                .more
                .contains("sample = Every::ms(41)")
        );
        assert!(
            next(&timed, "Change report to 44 ms")
                .more
                .contains("report = Every::ms(44)")
        );
        let elsewhere = follow("Report", "bluepill", Some(&timed));
        assert!(!elsewhere.can_revise() && elsewhere.practice.is_none());
        let topic = next(&timed, "What is borrowing?");
        assert!(!topic.can_revise() && topic.pending.is_none());
        assert!(!next(&topic, "Report").can_revise());
        for ambiguous in [
            "both",
            "not sampling",
            "yes",
            "either",
            "report or sample",
            "same",
            "no",
            "not the report",
        ] {
            let reply = next(&timed, ambiguous);
            assert!(
                reply.practice.is_none() && reply.pending.is_none(),
                "{ambiguous}: {reply:?}"
            );
            assert!(next(&reply, "Sample").change.is_none());
        }
        for value in [
            "0 ms",
            "0.1ms",
            "0.01 s or 3 ms",
            "123",
            "-60 ms",
            "1/2 s",
            "2.5 Hz",
            "4.294967296 ks",
            "4294968 ms",
            "1,200 ms",
            "do not use 999 ms",
            "100 to 200 ms",
            "200 ms on GPIO4",
        ] {
            let reply = next(&named, value);
            assert!(
                reply.practice.is_none() && reply.pending.is_none() && reply.change.is_none(),
                "{value}: {reply:?}"
            );
        }
    }

    #[test]
    fn qualifiers_must_not_be_lost_on_clock_edits() {
        let original = follow(COMPLEX, PROFILE, None);
        let pending = next(&original, "Use 45 ms instead");
        for input in [
            "Change my report interval to +60 ms",
            "Set report to 500 ms unless the switch is pressed",
            "Change report to 30 ms when hot",
            "Set report to at least 3 seconds",
            "Change sample to 200ms conditionally",
            "Set the sample to ≤400 ms",
            "Change the sampling rate to 10 Hz on Tuesdays",
            "Set report to 120 ms or more",
            "Change sampling to 50 ms if needed",
            "Change report to 1,000ms",
            "Change it to 30..70 ms",
        ] {
            for previous in [&original, &pending] {
                let result = next(previous, input);
                assert!(
                    result.change.is_none()
                        && result.practice.is_none()
                        && result.pending.is_none(),
                    "{input}"
                );
                assert_eq!(result.monitor, original.monitor, "{input}");
            }
        }
    }

    #[test]
    fn separate_revision_wordings() {
        assert!(
            CORPUS
                .lines()
                .filter(|s| !s.starts_with('#') && !s.is_empty())
                .count()
                >= 120
        );
        crate::tutor::coach::review("edits", "revision", CORPUS, 32, 29);
    }

    #[test]
    fn four_updates_keep_the_other_fields_and_never_touch_the_editor() {
        let initial = follow(COMPLEX, PROFILE, None);
        let report = next(&initial, "Now change only the report interval to 1 second.");
        assert!(
            report.change.as_deref() == Some("Report: 500 ms to 1000 ms."),
            "{report:?}"
        );
        assert_eq!(
            initial
                .more
                .replace("report = Every::ms(500)", "report = Every::ms(1000)"),
            report.more
        );
        let sample = next(&report, "Change the sampling rate to 40 Hz.");
        let window = next(&sample, "Now average the last 8 samples instead.");
        let settled = next(&window, "Change only the debounce interval to 35 ms.");
        let program = settled.practice.as_ref().expect("self-contained sketch");
        for required in [
            "sample = Every::ms(25)",
            "report = Every::ms(1000)",
            "[0_u32; 8]",
            "mv > 2400",
            "mv < 1700",
            "paused = !paused",
            ">= 35",
        ] {
            assert!(
                program.code.contains(required),
                "{required} missing: {settled:?}"
            );
        }
        assert!(!program.code.contains("STUDENT_ONLY"));
        assert!(initial.more.contains("report = Every::ms(500)"));
        let swapped = next(
            &settled,
            "Change the thresholds: LED on below 800 mV and off above 1.4 V.",
        );
        assert!(swapped.more.contains("!lit && mv < 800"));
        assert!(swapped.more.contains("lit && mv > 1400"));
        assert!(swapped.more.contains("report = Every::ms(1000)"));
    }

    #[test]
    fn no_partial_edits_or_reuse_after_a_board_or_topic_change() {
        let initial = follow(COMPLEX, PROFILE, None);
        for invalid in [
            "Now change it to 35 ms.",
            "Change the report interval to 0 ms.",
            "Change the sample interval to 200 us",
            "Change the window to 200 samples",
            "Change the report to 50 ms and sample to 1 second",
            "Change the heartbeat to 50 ms",
            "Set the debounce to 20 Hz instead",
            "Change the limits to on above 1.2 V and off below 2 V",
            "Change the sample rate to 13 Hz",
            "Change the sample interval from 10 ms to 20 ms",
            "Change report every 3 seconds and send over MQTT",
            "Now change the report period on GPIO22 to 100 ms",
            "Change report interval to 1 second or 4 seconds",
            "Change the sampling interval to -10ms",
            "Make both of them 2 seconds",
            "Use the ESP32-S3 instead",
            "Change only the blink color to blue",
            "Change the sample rate to 5Hz and reset the LED",
        ] {
            let result = next(&initial, invalid);
            assert!(
                result.practice.is_none() && !result.put && result.more.is_empty(),
                "{invalid}: {result:?}"
            );
            assert_eq!(result.monitor, initial.monitor, "lost context: {invalid}");
            let retry = next(&result, "Change the sample rate to 20 Hz");
            assert!(retry.more.contains("sample = Every::ms(50)"));
        }
        let switched = follow(
            "Change only the report interval to 250 ms",
            "bluepill",
            Some(&initial),
        );
        assert!(!switched.can_revise() && switched.practice.is_none());
        let other = next(&initial, "What does E0382 mean?");
        assert!(!other.can_revise() && !other.more.contains("input.milVolts()"));
        let orphan = next(&other, "Now change only the report interval to 1 second.");
        assert!(
            !orphan.can_revise()
                && orphan.also.contains("monitor first")
                && orphan.practice.is_none()
        );
    }

    #[test]
    fn edits_use_all_the_words_or_ask() {
        let original = follow(COMPLEX, PROFILE, None);
        let prior = original.monitor.unwrap();
        for request in [
            "Change the window to 9 kg",
            "Change the window to 9 samples conditionally",
            "Change the smoothing window to 17 samples per packet",
            "Now change the window to roughly 16 samples",
            "Set the moving window to 1.5 readings",
            "Change the window to $12",
            "Change the window to 28%",
            "Change the limits to LED on above 2.4 V and off below 0.9 V during startup",
            "Change thresholds on on above 2.6 V and off below 1.6 V",
            "Change the limits to on above below 1 V and off above 2 V",
            "Change the limits to on above 2 V and off below 1 V then log",
            "Change the limits to on above 2 V and off below 1 V maybe",
            "Change the report to 0.3.. seconds",
            "Change the report to 3--ms",
        ] {
            let result = next(&original, request);
            assert_eq!(result.monitor, Some(prior), "{request}");
            assert!(
                result.pending.is_none() && result.change.is_none(),
                "{request}"
            );
            assert!(
                result.practice.is_none() && result.more.is_empty() && !result.put,
                "{request}"
            );
            let recovered = next(&result, "Set the window to 7 samples instead");
            assert_eq!(
                recovered.monitor,
                Some(Monitor { window: 7, ..prior }),
                "{request}"
            );
        }
    }

    #[test]
    fn isolated_edits_preserve_other_fields() {
        let original = follow(COMPLEX, PROFILE, None);
        let prior = original.monitor.unwrap();
        for n in (1..=128).filter(|n| *n != prior.window) {
            for request in [
                format!("Use a {n}-sample window"),
                format!("Now average the last {n} samples instead."),
                format!("Set the window size to {n}"),
            ] {
                let result = next(&original, &request);
                assert_eq!(
                    result.monitor,
                    Some(Monitor { window: n, ..prior }),
                    "{request}"
                );
                assert!(
                    result.practice.is_some() && result.change.is_some(),
                    "{request}"
                );
            }
        }
        for above_on in [false, true] {
            for (low, high) in [(0, 1), (800, 1400), (3299, 3300)] {
                let (below, above) = if above_on {
                    ("off", "on")
                } else {
                    ("on", "off")
                };
                for request in [
                    format!(
                        "Change the limits to {below} below {low}mV and {above} above {high}mV"
                    ),
                    format!(
                        "Change the thresholds: LED {above} above {high} mV, {below} below {low} mV."
                    ),
                ] {
                    let expected = super::super::Band {
                        low,
                        high,
                        above_on,
                    };
                    let result = next(&original, &request);
                    assert_eq!(
                        result.monitor,
                        Some(Monitor {
                            band: Some(expected),
                            ..prior
                        }),
                        "{request}"
                    );
                    assert!(
                        result.practice.is_some() && result.change.is_some(),
                        "{request}"
                    );
                }
            }
        }
    }

    #[test]
    fn recordings_explain_the_right_setting_and_polarity() {
        let high = follow(COMPLEX, PROFILE, None);
        let low = follow(
            "Sample every 8ms. Turn on below 1.2 V and off above 1.8 V.",
            PROFILE,
            None,
        );
        assert_eq!(low.voice.as_deref(), Some("ask/coach-low"));
        assert!(low.text.contains("on below the lower limit"));
        assert_eq!(high.voice.as_deref(), Some("ask/how-threshold"));
        let window = next(&high, "Use a 9-sample window");
        assert_eq!(window.voice.as_deref(), Some("ask/coach-resize"));
        let report = next(&window, "Report every second");
        assert_eq!(report.voice.as_deref(), Some("ask/coach-reprint"));
        let retry = next(&report, "Now change it to 5 ms");
        assert_eq!(retry.voice.as_deref(), Some("ask/coach-retry"));
        assert!(retry.practice.is_none());
        let new_project = next(&retry, "Sample analog every 75 ms and print every 300 ms.");
        assert!(new_project.change.is_none());
        assert!(!new_project.more.contains("paused"));
        assert!(new_project.more.contains("sample = Every::ms(75)"));
    }

    #[test]
    fn retime_or_add_reporting_without_breaking_a_heartbeat() {
        let initial = follow(SIMPLE, PROFILE, None);
        let light = next(&initial, "Set the heartbeat to 2 Hz instead");
        assert!(light.more.contains("light = Every::ms(250)"), "{light:?}");
        let report = next(&light, "Now report every 2 seconds");
        assert!(report.more.contains("report = Every::ms(2000)"));
        let toggle = next(&report, "Change the toggle interval to 1.5 s");
        assert!(toggle.more.contains("light = Every::ms(1500)"));
        assert!(toggle.more.contains("board.button.is_pressed()"));
        assert!(toggle.more.contains("sample = Every::ms(40)"));
        let different = next(&toggle, "Print 42 in binary with 8 digits.");
        assert!(different.also.contains("00101010"));
        assert!(!different.can_revise());
    }
}
