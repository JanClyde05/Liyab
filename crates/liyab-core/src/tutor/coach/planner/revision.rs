//! Change one quantity on Lia's last monitor, not the currently open source.
//! The classifier proposes a field. A matching field name, a valid quantity,
//! and the original board are all required before rebuilding a sketch.
use super::super::tokens;
use super::{
    clarify, has, number, quantities, read_band, Answer, Context, Monitor, OnceLock, Parsed,
    Quantity, Router, Unit, INTERVAL,
};

const CORPUS: &str = include_str!("../../../../training/revisions.tsv");
const WHICH: &str = "Which setting? Try: change the sample interval to 25 ms, or change the report interval to 1 second.";
const SINGLE: &str = "Change just one setting at a time. Give both limits together for the alarm.";
const NO_PLAN: &str = "Start with a monitor first. For example: sample analog every 20 ms, average 4 samples and report every 500 ms.";

fn predict(phrase: &str) -> (&'static str, f64) {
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
        return Err("Keep this proposal on its original board and analog input. For another pin, device or algorithm, describe a fresh project.");
    }
    if has(
        words,
        &[
            "disable", "cancel", "remove", "not", "never", "without", "stop", "don't", "don",
            "except", "pause", "resume", "restart", "double", "half", "halve", "less", "more",
            "by", "either", "or", "between", "from",
        ],
    ) {
        return Err("Give the new absolute setting, not a relative change. The previous proposal is unchanged.");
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
            const SIZE: &str = "Use a whole window of 1 to 128 samples, for example: change the window to 8 samples.";
            if !amounts.is_empty() {
                return Err(SIZE);
            }
            let mut numbers = words.iter().filter_map(|s| {
                let raw = s.strip_suffix("-sample").unwrap_or(s);
                if raw.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == '-') {
                    Some(number(raw).unwrap_or(0))
                } else {
                    number(raw)
                }
            });
            let value = numbers
                .next()
                .filter(|n| (1..=128).contains(n))
                .ok_or(SIZE)?;
            if numbers.next().is_some()
                || has(
                    words,
                    &[
                        "percent", "times", "bits", "bytes", "seconds", "hz", "ms", "pins",
                    ],
                )
            {
                return Err(SIZE);
            }
            plan.window = value as usize;
            format!("Window: {} to {value} samples.", prior.window)
        }
        "band" => {
            let old = prior.band.ok_or("There is no threshold alarm on this monitor. For an alarm, start a new monitor with both limits. A heartbeat cannot share the same LED.")?;
            if !amounts.iter().all(|q| matches!(q.unit, Unit::V | Unit::Mv))
                || has(words, &["button", "press", "toggle", "blink"])
            {
                return Err(SINGLE);
            }
            let band = read_band(words, &amounts)?;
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
                        return Err("The alarm already controls this LED. Choose a different output for a heartbeat.");
                    }
                    if prior.light.is_none() {
                        return Err("There is no heartbeat to retime. Start a project with a sample and a toggle interval.");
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

pub(in crate::tutor) fn revise(
    question: &str,
    cx: &Context<'_>,
    previous: Option<Monitor>,
) -> Option<Answer> {
    let words = tokens(question);
    if !refers(&words, previous.is_some()) {
        return None;
    }
    let Some(prior) = previous else {
        return Some(clarify(NO_PLAN));
    };
    if cx.board.id != prior.board_id || cx.lesson.is_some() || !cx.board.can_build() {
        return Some(clarify(NO_PLAN));
    }
    // Speak about the revised field, not the previous job. The exact numbers
    // remain in the visible change note, never guessed by the recording.
    let result = revised(prior, &words, predict(question)).and_then(|(next, summary)| {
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
    Some(result.unwrap_or_else(|message| {
        let mut reply = clarify(message);
        reply.text = crate::tutor::said("coach-retry").to_owned();
        reply.voice = Some("ask/coach-retry".into());
        reply.monitor = Some(prior);
        reply
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{boards, tutor};
    use std::collections::BTreeSet;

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
    fn separate_revision_wordings() {
        let test = [
            ("sample", "adjust how frequently the input is sampled"),
            ("sample", "use another sampling period"),
            ("sample", "update the sensor acquisition frequency"),
            ("sample", "now take a measurement every 75 ms"),
            ("report", "set the logging rate"),
            (
                "report",
                "now change the serial report interval to 1 second",
            ),
            ("report", "print the result every 6 seconds instead"),
            ("report", "send serial updates every 250 ms now"),
            ("window", "use a rolling mean of 14 values instead"),
            ("window", "make it a 13-sample window"),
            ("window", "change the averaging length"),
            ("window", "now average the last 20 readings"),
            ("band", "change the two thresholds"),
            ("band", "switch off below 750 mV and on above 1.2 V instead"),
            ("band", "set my alarm limits"),
            ("band", "replace the hysteresis levels"),
            ("light", "adjust the status led frequency"),
            ("light", "change how fast the heartbeat blinks"),
            ("light", "make the lamp toggle every 160 ms"),
            ("light", "change the blink time"),
            ("debounce", "adjust the switch debounce"),
            ("debounce", "now settle the button for 23 ms"),
            ("debounce", "adjust the debounce for the pushbutton"),
            ("debounce", "use a shorter button settling time"),
            ("ambiguous", "make it quicker"),
            ("ambiguous", "instead use 89 ms"),
            ("ambiguous", "change both"),
            ("ambiguous", "adjust that timer please"),
            ("fresh", "why is my variable borrowed"),
            ("fresh", "what does a breakpoint mean"),
            ("fresh", "how do I upload code"),
            ("fresh", "explain this compiler error"),
        ];
        let training: BTreeSet<_> = CORPUS
            .lines()
            .filter(|r| !r.is_empty() && !r.starts_with('#'))
            .map(|row| row.split_once('\t').unwrap().1.to_lowercase())
            .collect();
        assert!(training.len() >= 120);
        let mut unique = BTreeSet::new();
        let mut correct = 0;
        for (wanted, sentence) in test {
            assert!(unique.insert(sentence));
            assert!(!training.contains(&sentence.to_lowercase()));
            let (guess, score) = predict(sentence);
            if guess == wanted {
                correct += 1;
            } else {
                println!("revision miss {wanted} -> {guess} at {score:.2}: {sentence}");
            }
        }
        println!("revision holdout: {correct}/{}", test.len());
        assert!(
            correct * 100 >= 85 * test.len(),
            "revise the classifier before release"
        );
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
