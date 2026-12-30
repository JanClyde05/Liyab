//! A small supervised router for parameterized, local coding problems.
//! The model chooses an intent. Checked slots and Rust builders, not predicted
//! tokens, determine code. Never train on arbitrary student input.
mod lights;
mod planner;
mod units;

pub(super) use planner::{AdcQuestion, Monitor, Pending, resume_adc, revise};

use super::{Answer, Context, Manner, begun, pins};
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

/// Spellings that mean the same thing to the router. `Some(None)` drops a filler
/// word. `None` means the word is not in this table.
fn synonym(word: &str) -> Option<Option<&'static str>> {
    Some(Some(match word {
        "a" | "an" | "the" | "please" | "this" | "i" | "my" | "in" | "for" | "of" => return Some(None),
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
        _ => return None,
    }))
}

/// What the table gives a regular inflection of one of its own words: "chatters"
/// and "chattered" mean what "chatter" means, "reported" what "report" means. Only
/// a stem that the table already knows, as a spelling or as a meaning, is taken.
/// An unknown word is never cut down to a known one by accident: "pass" is not "pas".
fn inflected(word: &str) -> Option<&'static str> {
    const MEANINGS: &[&str] = &[
        "blink", "pixel", "websocket", "analog", "button", "toggle", "log", "print", "sample",
        "average", "key", "read", "debounce", "press", "report",
    ];
    if word.len() < 5 || !word.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }
    let mut stems = Vec::new();
    for (suffix, restore) in [("es", ""), ("s", ""), ("ing", ""), ("ing", "e"), ("ed", ""), ("ed", "e"), ("d", "")] {
        if let Some(stem) = word.strip_suffix(suffix) {
            if stem.len() >= 3 {
                stems.push(format!("{stem}{restore}"));
            }
        }
    }
    stems.iter().find_map(|stem| match synonym(stem) {
        Some(Some(meaning)) => Some(meaning),
        Some(None) => None,
        None => MEANINGS.iter().find(|m| **m == stem.as_str()).copied(),
    })
}

fn features(text: &str, intent: bool) -> BTreeSet<String> {
    let words = tokens(text);
    let mut out = BTreeSet::new();
    let mut last = String::new();
    for token in &words {
        let word = match synonym(token) {
            Some(None) => continue,
            Some(Some(meaning)) => meaning.to_owned(),
            None if token.starts_with(|c: char| c.is_ascii_digit()) => "#".to_owned(),
            None => token.clone(),
        };
        out.insert(word.clone());
        if !last.is_empty() {
            out.insert(format!("{last} {word}"));
        }
        last = word;
    }
    add_cues(&words, &mut out, intent);
    out
}

const NUMBER_WORDS: &str = "one two three four five six seven eight nine ten eleven twelve fifteen twenty thirty fifty hundred";

fn is_amount(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit())
        || NUMBER_WORDS.split_ascii_whitespace().any(|n| n == word)
}

/// How many separate rates a request states: "50 measurements per second", "every
/// 2 seconds", "at 4 Hz", "ten times a second". Two of them are two schedules.
fn stated_rates(words: &[String]) -> usize {
    const UNITS: &str = "second seconds sec secs minute minutes min hour hours ms millisecond milliseconds s";
    let unit = |w: Option<&String>| w.is_some_and(|w| UNITS.split_ascii_whitespace().any(|u| u == w));
    let mut rates = 0;
    for (at, word) in words.iter().enumerate() {
        let next = words.get(at + 1);
        let rate = match word.as_str() {
            "per" => unit(next),
            "every" => true,
            "hz" | "hertz" => at > 0 && is_amount(&words[at - 1]),
            "times" => next.is_some_and(|w| w == "a") && unit(words.get(at + 2)),
            w => w.ends_with("hz") && w.len() > 2 && w.starts_with(|c: char| c.is_ascii_digit()),
        };
        rates += usize::from(rate);
    }
    rates
}

/// A number that counts the flashes themselves: "six LED flashes", "4 short pulses".
/// "for two seconds" counts seconds, not flashes, and does not make a sequence finite.
fn counted_events(words: &[String]) -> bool {
    const EVENTS: &str = "flashes flash blinks blink pulses pulse toggles blips";
    words.iter().enumerate().any(|(at, word)| {
        (is_amount(word) && word != "one")
            && words[at + 1..]
                .iter()
                .take(3)
                .any(|w| EVENTS.split_ascii_whitespace().any(|e| e == w))
            && !words[at + 1..]
                .iter()
                .take_while(|w| !EVENTS.split_ascii_whitespace().any(|e| e == *w))
                .take(3)
                .any(|w| matches!(w.as_str(), "second" | "seconds" | "ms" | "minutes" | "hz" | "per" | "every"))
    })
}

// Sparse interaction terms, not labels or commands. Fit their weights on the
// same training split as the words. The checker can remove them for ablations.
fn add_cues(words: &[String], out: &mut BTreeSet<String>, intent: bool) {
    let terms: BTreeSet<_> = words.iter().chain(out.iter()).map(String::as_str).collect();
    let has = |list: &str| list.split_ascii_whitespace().any(|s| terms.contains(s));
    let light = has("led pulse pulses blink heartbeat toggle indicator blinker train");
    let finite = has(
        "burst finite bounded sequence pulses train times once twice thrice count repeat stop limit finish phases",
    ) || (has("blink pulses pulse")
        && has("two three four five six seven eight nine ten twelve")
        && !has("seconds second ms duration hertz hz"));
    let concurrent = has(
        "while during still asynchronous asynchronously responsive nonblocking without no polling concurrently parallel elapsed microsecond microseconds",
    ) || terms.contains("state machine");
    let contact = has(
        "steady debounce stability stabilization stable stabilize stabilise bounce bounces settling settle contact contacts chatter",
    );
    let limits = has(
        "threshold thresholds boundaries hysteresis band cutoff cutoffs limits deadband trigger alarm trip",
    ) || (has("above below") && has("mv voltage volts v"));
    // In 'log sensor readings', readings are the object, not a second clock.
    let output = has(
        "report print output log display displays emit write publish console send serial show transmit readout",
    ) && !has("pin high low")
        && !(light && has("show") && !has("display log serial print report"));
    let sample = has(
        "sample sampled conversion conversions measurement analog poll polling acquisition acquire capture collect measure measuring sensor",
    );
    // The verb in 'what does ... mean?' isn't a moving average.
    let definition = has("does do did would could will") && words.iter().any(|s| s == "mean");
    let aggregate = !definition
        && (has("window average averaging smooth smoothing mean rolling")
            || words
                .iter()
                .any(|w| w.ends_with("-sample") || w.ends_with("-point")));
    let generic = has("ms seconds s us second hz interval period time rate timer")
        && !(light || contact || sample || output || aggregate || limits || has("button"));
    // Object and action together distinguish a polling loop from two jobs.
    // Keep these additions separable from the round 6 vector for replay.
    let key = has("key keys button switch keypress keypresses pushbutton");
    let analog = has("analog sensor voltage conversion conversions acquisition measurement");
    let write =
        output || has("printout printouts readouts shown printed logs logging console terminal");
    let read =
        has("read sample measure acquire conversion conversions collect measurement measurements");
    let changing = has(
        "both pair different rates another time clocks timers often slower slowly frequently less faster fast separate schedules meanwhile cadence",
    );
    let numbers = has("format binary hex octal digits width hexadecimal signed decimal padding");
    let noise = has(
        "noise noisy chattering ghost phantom false spurious duplicate extra bounce chatter bouncing debounce",
    );
    let pair = has("thresholds limits voltages boundaries cutoffs")
        || (has("pair both two high low upper lower") && has("levels voltage points alarm trip"));
    let checking = key
        || has(
            "input poll polling parallel check concurrently tasks responsive checking watching while during",
        );
    let acquire = has("acquisition sample poll capture read")
        && has("timer interval ms rate hz period s cadence");
    let bright = has("high on lit bright active");
    let dark = has("low off dark unlit inactive");
    // Resolution can describe an integer, a timer or an ADC. Learn the joint
    // evidence for a physical scale separately from the programming vocabulary.
    // Keep the original lexical and cue features unchanged for historical fits.
    let resolution = has("bit bits resolution depth precision")
        || words
            .iter()
            .any(|w| w.ends_with("-bit") || w.ends_with("-bits"));
    let voltage = has("volt volts mv voltage millivolts potential vref full-scale")
        || words.iter().any(|w| {
            w.strip_suffix('v').is_some_and(|s| {
                let value = s.strip_suffix('m').unwrap_or(s);
                value.starts_with(|c: char| c.is_ascii_digit())
            })
        });
    let count_word =
        has("count counts code codes register digital reading raw digitized steps result");
    let scale = has("reference vref full-scale scale converter adc conversion");
    let types = has(
        "rust compiler iterator iterators string parse type result byte bytes cast vector unwrap trait option array",
    );
    let flags = [
        (
            "@8:code-voltage",
            intent && count_word && voltage && !limits,
        ),
        (
            "@8:voltage-scale",
            intent && voltage && (resolution || scale) && !limits,
        ),
        (
            "@8:signal-width",
            intent && resolution && (analog || has("adc converter vref")) && !numbers,
        ),
        (
            "@8:types",
            intent && types && !voltage && !has("format print hex binary octal digits"),
        ),
        (
            "@8:radix",
            intent
                && numbers
                && has("hex binary octal digits padding hexadecimal padded")
                && !voltage,
        ),
        ("@7:key-loop", light && key && !analog && !finite),
        ("@7:dispatch", analog && write && read && !numbers),
        (
            "@7:cadences",
            write && (read || analog) && changing && !numbers,
        ),
        (
            "@7:edge-noise",
            noise
                && (key || has("press contacts contact edges events taps"))
                && !has("count tally increment total counter accumulate"),
        ),
        (
            "@7:publish",
            write && !numbers && !light && !has("high low pin waveform dark unlit off on"),
        ),
        ("@7:boundaries", pair),
        (
            "@7:sense-and-drive",
            analog && light && !has("above below thresholds alarm hysteresis mv"),
        ),
        ("@7:limited-and-input", light && finite && checking),
        ("@7:bounded-switch", light && finite && key),
        (
            "@7:ide",
            has(
                "appearance editor font shortcut debugger breakpoint compiler library lessons menu typeface",
            ),
        ),
        ("@7:read-clock", acquire && !write && !aggregate && !limits),
        ("@7:dark", dark && !bright),
        ("@7:bright", bright && !dark),
        (
            "@7:concurrent-acquisition",
            light
                && analog
                && (checking || has("independent independently alongside simultaneous")),
        ),
        ("@finite-async", light && finite && concurrent),
        ("@periodic-async", light && !finite && concurrent),
        ("@repeat", light && finite && !concurrent),
        ("@light", light && !has("high low dark on off lit")),
        ("@output", output),
        ("@sample", sample && !output),
        (
            "@sensor-light",
            light
                && has("analog sensor voltage")
                && (aggregate || has("read log print sample independently jobs polling")),
        ),
        ("@aggregate", aggregate),
        ("@contacts", contact),
        ("@limits", limits),
        ("@generic-clock", generic),
        (
            "@question",
            has("explain why who what which where does tutorial")
                && !has("often many frequently long"),
        ),
        ("@current", has("current microamps milamps milliamp meter")),
        (
            "@cycles",
            light && (has("frequency hertz hz") || words.iter().any(|w| w.ends_with("hz"))),
        ),
        (
            "@decimal-method",
            has("dec") || words.iter().any(|w| w.contains(".dec")),
        ),
        (
            "@count-events",
            has("key button press activations")
                && has("count tally total visits accumulate counter number increment"),
        ),
        (
            "@resolution",
            has("analog converter counts raw")
                && (has("bit bits resolution reference scale convert code")
                    || words.iter().any(|w| w.ends_with("-bit"))),
        ),
        (
            "@high",
            !output && !limits && has("on high active bright lit"),
        ),
        ("@low", !output && !limits && has("off low inactive dark")),
    ];
    // Round 9. Added beside the earlier cues, never in place of them, so that every
    // historical fit can still be replayed by removing the "@9:" terms.
    let lemmas: BTreeSet<&str> = words.iter().filter_map(|w| inflected(w)).collect();
    let lemma = |list: &str| list.split_ascii_whitespace().any(|s| lemmas.contains(s));
    // A regular inflection means what its stem means: "chatters", "bounces".
    let contacts = "steady debounce stability stabilization stable stabilize stabilise bounce bounces settling settle contact contacts chatter";
    const SYMPTOMS: &str = "noise noisy chatter chattering ghost phantom false spurious duplicate extra bounce bouncing glitch flicker";
    let symptom = words.iter().any(|word| {
        let forms = [
            Some(word.as_str()),
            word.strip_suffix("es"),
            word.strip_suffix('s'),
            word.strip_suffix("ed"),
            word.strip_suffix('d'),
        ];
        forms
            .into_iter()
            .flatten()
            .any(|form| SYMPTOMS.split_ascii_whitespace().any(|s| s == form))
    });
    // Two stated rates with a measurement and a report are two schedules.
    let rates = stated_rates(words);
    let counted = light && counted_events(words);
    let extra = [
        ("@9:contacts", contact || lemma(contacts)),
        // A symptom of the contacts, in any regular inflection. "Debounced" names the
        // remedy, and a counter of debounced presses is still a counter.
        (
            "@9:edge-noise",
            symptom
                && (key || has("press contacts contact edges events taps"))
                && !has("count tally increment total counter accumulate"),
        ),
        ("@9:cadences", write && (read || analog) && (changing || rates >= 2) && !numbers),
        // A finite light sequence with no other work: no input is checked meanwhile.
        ("@9:repeat", light && (finite || counted) && !concurrent && !checking),
        // The same counted sequence while other work goes on.
        ("@9:finite-async", light && (finite || counted) && concurrent),
        // Round 10: the case the older finite rule missed. Supersedes two older cues.
        ("@10:counted-async", counted && concurrent && !finite),
        // Round 10: the defining property of a burst, a finite sequence while other work goes
        // on, whether or not the request names an LED ("a short high and low sequence seven
        // times while looking for switch input"). The light cues above all need a light word.
        (
            "@10:finite-concurrent",
            finite
                && (concurrent || checking)
                && !analog
                && !has("count tally increment total counter accumulate"),
        ),
    ];
    for (term, present) in flags {
        if present {
            out.insert(term.into());
        }
    }
    if intent {
        for (term, present) in extra {
            if present {
                out.insert(term.into());
            }
        }
    }
}

/// Round 10: versioned features. A newer cue may supersede older ones that state a wrong
/// fact for the same sentence. The export keeps every term, so each historical fit still
/// replays; only the current model leaves out what is superseded. Mirrored in
/// tools/lia_study.py (SUPERSEDES), and the verifier checks that both agree.
const SUPERSEDES: &[(&str, &[&str])] = &[
    // A counted sequence beside a time unit, with concurrent work: the older cues assumed no
    // count and called it a periodic light.
    ("@10:counted-async", &["@periodic-async", "@7:key-loop"]),
];

fn effective(mut terms: BTreeSet<String>) -> BTreeSet<String> {
    for (newer, older) in SUPERSEDES {
        if terms.contains(*newer) {
            for term in *older {
                terms.remove(*term);
            }
        }
    }
    terms
}

/// Round 10: reviewed label corrections. The training files are never edited, because their
/// prefixes replay rounds 6 to 8. The current fit uses the corrected label.
const CORRECTIONS: &str = include_str!("../../training/corrections.tsv");

/// The corrected label of a training row, when a reviewed correction applies to it.
#[doc(hidden)]
pub fn corrected_label(task: &str, original: &str, query: &str) -> Option<&'static str> {
    CORRECTIONS
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|fields| fields.len() == 5 && fields[0] == task && fields[3] == query)
        .map(|fields| {
            assert_eq!(fields[1], original, "a correction names the wrong original label: {query}");
            fields[2]
        })
}

// A normalized class centroid in the space of words and adjacent word pairs.
// Rare features carry more information than common words such as 'how'.
// Numeric job cues belong only to the task classifier. They must not
// move the separate centroids for time roles or follow-up edits.
struct Router<const INTENT: bool = false> {
    weights: BTreeMap<String, f64>,
    centers: BTreeMap<&'static str, BTreeMap<String, f64>>,
}

impl<const INTENT: bool> Router<INTENT> {
    fn fit(training: &'static str) -> Self {
        let mut centers = BTreeMap::<&str, BTreeMap<String, f64>>::new();
        let mut weights = BTreeMap::<String, f64>::new();
        let mut n: f64 = 0.0;
        for line in training
            .lines()
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            let (label, query) = line.split_once('\t').expect("intent and question");
            let label = if INTENT {
                corrected_label("intent", label, query).unwrap_or(label)
            } else {
                label
            };
            let row = centers.entry(label).or_default();
            n += 1.0;
            for term in effective(features(query, INTENT)) {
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
        let sample = effective(features(text, INTENT));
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
    static MODEL: OnceLock<Router<true>> = OnceLock::new();
    MODEL.get_or_init(|| Router::fit(CORPUS)).predict(text)
}

/// Round 14: the requests the coach is for, as its router learned them: every line of its
/// training corpus that has a topic. A reply of the coach that is not a program is given
/// only to a question near one of these.
pub(super) fn requests() -> impl Iterator<Item = &'static str> {
    CORPUS
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.split_once('\t'))
        .filter(|(topic, _)| *topic != "other")
        .map(|(_, request)| request)
}

/// Inspection for the offline checker. Use the same fitted models and exact
/// normalization as Ask. Scores are cosine similarities, not probabilities.
#[doc(hidden)]
pub fn inspect_route(task: &str, phrase: &str) -> Option<(&'static str, f64, BTreeSet<String>)> {
    let (label, score) = match task {
        "intent" => route(phrase),
        "timing" => planner::timing_role(phrase),
        "revision" => planner::inspect_revision(phrase),
        _ => return None,
    };
    Some((label, score, features(phrase, task == "intent")))
}

/// Historical probes are regressions, not blind release evidence. Keep the
/// original denominators and no fewer matches than before the review.
#[cfg(test)]
fn review(group: &str, task: &str, training: &str, size: usize, minimum: usize) {
    let train: BTreeSet<_> = training
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .map(|s| s.split_once('\t').unwrap().1.to_lowercase())
        .collect();
    let mut seen = BTreeSet::new();
    let mut hits = 0;
    for line in include_str!("../../evaluation/routing.tsv").lines() {
        if line.starts_with('#') {
            continue;
        }
        let mut fields = line.split('\t');
        if fields.next() != Some(group) {
            continue;
        }
        assert_eq!(fields.next(), Some(task));
        let wanted = fields.next().unwrap();
        let phrase = fields.next().unwrap();
        assert!(fields.next().is_none());
        assert!(!train.contains(&phrase.to_lowercase()));
        assert!(seen.insert(phrase.to_lowercase()));
        let (label, score, _) = inspect_route(task, phrase).unwrap();
        if wanted == label {
            hits += 1;
        } else {
            println!("{group} miss {wanted} -> {label} at {score:.2}: {phrase}");
        }
    }
    println!("{group}: {hits}/{}", seen.len());
    assert_eq!(seen.len(), size);
    assert!(
        hits >= minimum,
        "{group}: fewer matches than the historical baseline"
    );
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

/// And the tens, which stand in a sentence more often than in a program.
fn cardinal(word: &str) -> Option<u32> {
    match word {
        "twenty" => Some(20),
        "thirty" => Some(30),
        "forty" => Some(40),
        "fifty" => Some(50),
        "sixty" => Some(60),
        "seventy" => Some(70),
        "eighty" => Some(80),
        "ninety" => Some(90),
        _ => number(word),
    }
}

/// A number with up to three places, in thousandths: "2" is 2000 and "0.25" is 250.
fn thousandths(word: &str) -> Option<u32> {
    if let Some(whole) = number(word) {
        return whole.checked_mul(1000);
    }
    let (whole, part) = word.split_once('.')?;
    let places = u32::try_from(part.len()).ok().filter(|places| (1..=3).contains(places))?;
    let whole = if whole.is_empty() { 0 } else { unsigned(whole)? };
    whole.checked_mul(1000)?.checked_add(unsigned(part)? * 10_u32.pow(3 - places))
}

/// Round 27: a rate and a time that are put in words, as the numbers a program is made with. "At a quarter hertz for exactly
/// one minute" is 0.25 Hz for 60 seconds, and "fifty cycles per second" is 50 Hz: she had asked back at both. Only where
/// nothing is left to ask is anything put in other words: a rate with its time, a light that flashes so many times a
/// second, or how often something goes through a WebSocket.
pub(super) fn with_plain_rates(text: &str) -> String {
    let said: Vec<&str> = text.split_whitespace().collect();
    let plain: Vec<String> = said
        .iter()
        .map(|word| word.to_lowercase().trim_matches(|letter: char| !letter.is_ascii_alphanumeric()).to_string())
        .collect();
    let word = |at: usize| plain.get(at).map_or("", String::as_str);
    let is_in = |list: &str, word: &str| list.split_ascii_whitespace().any(|known| known == word);
    let says = |list: &str| plain.iter().any(|word| is_in(list, word));
    let flashes = says("blink blinks blinking flash flashes flashing");
    let toggles = says("toggle toggles toggling") && !flashes;
    let goes_through_a_socket = says("websocket websockets") || plain.windows(2).any(|pair| pair[0] == "web" && is_in("socket sockets", &pair[1]));
    let mut put: Vec<String> = Vec::new();
    let (mut has_rate, mut has_time, mut is_whole) = (false, false, false);
    let mut at = 0;
    while at < said.len() {
        let share = match word(at) {
            "quarter" => Some("0.25"),
            "half" => Some("0.5"),
            _ => None,
        };
        // "A quarter hertz", "half a hertz", "a quarter of a hertz".
        let unit = (1..=3)
            .find(|far| is_in("hertz hz", word(at + far)))
            .filter(|far| (1..*far).all(|step| is_in("a of one", word(at + step))));
        if let (Some(share), Some(far)) = (share, unit) {
            put.extend([share.to_string(), "hz".to_string()]);
            has_rate = true;
            at += far + 1;
            continue;
        }
        let many = cardinal(word(at));
        // "Five times a second" has one word more than "twice a second".
        let named = if word(at) == "twice" { 0 } else { usize::from(is_in("cycles times flashes blinks", word(at + 1))) };
        let is_a_rate = (named == 1 || word(at) == "twice")
            && is_in("per a each every", word(at + named + 1))
            && word(at + named + 2) == "second";
        if let Some(many) = many.filter(|many| is_a_rate && *many > 0) {
            // Ten toggles a second are one every 100 ms, and five flashes.
            if toggles && 1000 % many == 0 {
                put.extend(["every".to_string(), (1000 / many).to_string(), "ms".to_string()]);
                is_whole = true;
            } else {
                put.extend([many.to_string(), "hz".to_string()]);
                has_rate = true;
                is_whole |= flashes;
            }
            at += named + 3;
            continue;
        }
        // "Every half second".
        let milliseconds = match word(at) {
            "quarter" => Some("250"),
            "half" => Some("500"),
            _ => None,
        };
        let after = if word(at + 1) == "a" { 2 } else { 1 };
        let is_every = put.last().is_some_and(|before| before.eq_ignore_ascii_case("every"));
        if let Some(milliseconds) = milliseconds.filter(|_| goes_through_a_socket && is_every && word(at + after) == "second") {
            put.extend([milliseconds.to_string(), "ms".to_string()]);
            is_whole = true;
            at += after + 1;
            continue;
        }
        // "For one minute" is how long it lasts. An hour is no matter of a loop that counts its flashes.
        let lasts = put.iter().rev().take(2).any(|before| before.eq_ignore_ascii_case("for"));
        let minutes = many.or_else(|| (word(at) == "a").then_some(1)).filter(|many| *many <= 10 && lasts);
        if let Some(minutes) = minutes.filter(|_| is_in("minute minutes min mins", word(at + 1))) {
            put.extend([(minutes * 60).to_string(), "seconds".to_string()]);
            has_time = true;
            at += 2;
            continue;
        }
        let unit = word(at).trim_start_matches(|letter: char| letter.is_ascii_digit() || letter == '.');
        has_rate |= is_in("hz hertz", unit);
        has_time |= is_in("ms milsec millisecond milliseconds s sec secs second seconds", unit)
            && (unit.len() < word(at).len() || at.checked_sub(1).is_some_and(|before| cardinal(word(before)).is_some()));
        put.push(said[at].to_string());
        at += 1;
    }
    if is_whole || has_rate && has_time { put.join(" ") } else { text.to_string() }
}

/// How often something is to happen. Round 22: "at once" is no count, and neither is the one of "while the
/// first one flashes": both had made a program that flashes one light a single time.
fn counts(words: &[String]) -> impl Iterator<Item = u32> + '_ {
    words.iter().enumerate().filter_map(|(at, token)| {
        let before = at.checked_sub(1).map(|at| words[at].as_str());
        let follows = words.get(at + 1).map(String::as_str);
        let is_count = match token.as_str() {
            "once" => before != Some("at"),
            "twice" => !matches!(follows, Some("as" | "the")),
            "one" => false,
            _ => matches!(follows, Some("times" | "blinks" | "flashes" | "pulses")),
        };
        number(token).filter(|_| is_count)
    })
}

/// Whether more than one light is asked for: "blink two leds", "make the other lamp flash". The programs made
/// here know the light of the board alone, so such a question is for the notes. "Two LED flashes" is one light.
fn more_than_one_light(words: &[String]) -> bool {
    const MANY: &str = "both multiple several many another other";
    const LIGHTS: &str = "led leds light lights lamp lamps";
    // Between a number and a light these say that the number counts something else.
    const COUNTED: &str = "times time ms millisecond milliseconds s sec second seconds minute minutes hz hertz percent the a an my";
    let is_in = |list: &str, word: &str| list.split_ascii_whitespace().any(|known| known == word);
    words.iter().enumerate().any(|(at, word)| {
        let before = at.checked_sub(1).map_or("", |at| words[at].as_str());
        let is_many = match word.as_str() {
            "twice" => false,
            "second" => matches!(before, "a" | "the" | "my"),
            word => is_in(MANY, word) || number(word).is_some_and(|many| (2..=12).contains(&many)),
        };
        let then = |far: usize| words.get(at + far).map_or("", String::as_str);
        let light = if is_in(LIGHTS, then(1)) {
            Some(1)
        } else {
            (is_in(LIGHTS, then(2)) && !is_in(COUNTED, then(1))).then_some(2)
        };
        is_many && light.is_some_and(|far| !matches!(then(far + 1), "flashes" | "blinks" | "pulses" | "toggles" | "blips"))
    })
}

fn count(words: &[String]) -> Option<u32> {
    counts(words).next()
}

const NEED_PHASES: &str = "Label each phase once. For example: 80 ms on and 220 ms off.";

/// Link labels and time spans in order. A label between two times must not
/// be consumed twice. Both "on 10 ms off 40 ms" and "10 ms on 40 ms off"
/// are valid. Do not infer a duration order from a count or an unrelated LED.
fn phase_labels(words: &[String], spans: &[(usize, usize)]) -> Option<Vec<&'static str>> {
    let adjacent = |i: usize, (start, end): (usize, usize)| {
        i == end
            || i + 1 == start
            || (i + 2 == start && matches!(words[i + 1].as_str(), "for" | "of"))
    };
    let mut labels = Vec::new();
    for (i, word) in words.iter().enumerate() {
        let label = match word.as_str() {
            "on" if matches!(
                words.get(i + 1).map(String::as_str),
                Some("the" | "my" | "a")
            ) =>
            {
                continue;
            }
            "on" | "high" | "lit" => "on",
            "off" | "low" | "dark" => "off",
            "debounce" | "debouncing" => "debounce",
            _ => continue,
        };
        if spans.iter().any(|&span| adjacent(i, span)) {
            labels.push((i, label));
        }
    }
    if labels.is_empty() && spans.len() == 1 {
        return Some(vec!["both"]);
    }
    if labels.len() != spans.len() {
        return None;
    }
    labels
        .into_iter()
        .zip(spans)
        .map(|((i, label), &span)| adjacent(i, span).then_some(label))
        .collect()
}

#[derive(Clone, Copy)]
struct Interval {
    start: usize,
    end: usize,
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
            "s" | "sec" | "secs" | "second" | "seconds" => true,
            "us" | "microsec" | "microseconds" | "microsecond" | "minutes" | "minute" | "hours"
            | "hour" | "hz" | "khz" => return None,
            _ => continue,
        };
        let value = if !prefix.is_empty() {
            prefix
        } else {
            let prev = words.get(at.checked_sub(1)?)?;
            if prev == "every" { "1" } else { prev }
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
        let start = if prefix.is_empty() {
            at.checked_sub(1)?
        } else {
            at
        };
        found.push(Interval {
            start,
            end: at + 1,
            ms,
        });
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
    // Do not silently ignore a second physical quantity or a second clock.
    if words.iter().any(|word| {
        let unit = word.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '-');
        matches!(
            unit,
            "v" | "mv" | "volt" | "volts" | "millivolts" | "a" | "ma" | "ua" | "khz" | "mhz"
        ) && (unit != "a" || unit != word)
    }) {
        return clarify(
            "Please give just the LED rate in Hz and duration in seconds or ms. A voltage or current is a separate quantity.",
        );
    }
    let mut rates = vec![];
    for (i, token) in words.iter().enumerate() {
        if let Some(prefix) = token
            .strip_suffix("hz")
            .or_else(|| token.strip_suffix("hertz"))
        {
            let rate = if prefix.is_empty() {
                i.checked_sub(1).and_then(|at| thousandths(&words[at]))
            } else {
                thousandths(prefix)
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
    // In thousandths, for a light that blinks once in four seconds has a rate as well.
    let thousandths = *hz;
    let hz = f64::from(thousandths) / 1000.0;
    if thousandths == 0 || 500_000 % thousandths != 0 {
        return clarify(
            "This example uses equal whole-millisecond half periods. That rate needs finer timing. Would a hardware timer be suitable?",
        );
    }
    let half = 500_000 / thousandths;
    let n = length.ms / (2 * half);
    if n == 0 || n > 10_000 || length.ms % (2 * half) != 0 {
        return clarify(
            "Choose a duration containing a whole number of cycles, at most 10000 for this example.",
        );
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
        return clarify(
            "This rate example is a blocking 50 percent blink on the board light. Which other behavior do you need?",
        );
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
    let code = format!(
        "for _ in 0..{n} {{\n    {lit}\n    wait_ms({half});\n    board.led.off();\n    wait_ms({half});\n}}"
    );
    reply(
        "Rate and duration",
        "coach-blink",
        Manner::Time,
        format!(
            "Nominal {hz} Hz, {n} cycles in {} ms. Each half is {half} ms. GPIO and software add overhead. Use a peripheral timer for precision.",
            length.ms
        ),
        code,
        "lab-timer-wrap",
        true,
    )
}

fn paint(words: &[String], cx: &Context<'_>) -> Answer {
    if !cx.board.led.is_some_and(|led| led.pixel && led.on_board) {
        return board_note(
            cx,
            "This profile has no onboard RGB pixel. A plain LED cannot select a color. Are you using an external strip?",
        );
    }
    let choices: Vec<_> = COLORS
        .iter()
        .filter(|(name, _)| words.iter().any(|w| w == name))
        .collect();
    let [choice] = choices.as_slice() else {
        return clarify(
            "Choose one color, for example dim blue. For a sequence, specify the color order and interval.",
        );
    };
    let percents: Vec<_> = words.windows(2).filter(|p| p[1] == "percent").collect();
    let dim = words
        .iter()
        .any(|w| matches!(w.as_str(), "dim" | "faint" | "low" | "soft"));
    let quantities = words
        .iter()
        .filter(|w| w.starts_with(|c: char| c == '-' || c.is_ascii_digit()))
        .count();
    let peak = match percents.as_slice() {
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
        _ => {
            return clarify(
                "Give one color and a brightness from 0 to 100 percent. Is this the onboard pixel?",
            );
        }
    };
    let [r, g, b] = choice.1.map(|value| (value * peak + 127) / 255);
    reply(
        "Set the onboard pixel",
        "coach-color",
        Manner::Chip,
        format!(
            "{} uses {}. I chose {peak} of 255 for the strongest channel. The kit handles the wire order.",
            cx.board.name,
            cx.board.led.unwrap().pin
        ),
        format!("board.led.color({r}, {g}, {b});"),
        "lab-pico-pixel",
        true,
    )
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
        let suffix = ["-bit", "-digit"].iter().find_map(|s| word.strip_suffix(s));
        let length =
            |term: Option<&str>| matches!(term, Some("digits" | "bits" | "places" | "characters"));
        let named_base = matches!(
            next,
            Some("binary" | "hexadecimal" | "hex" | "octal" | "decimal")
        );
        let minimum = length(next) || named_base && length(words.get(i + 2).map(String::as_str));
        if suffix.is_some() || (minimum || before == Some("width")) && number(word).is_some() {
            let Some(size) = number(suffix.unwrap_or(word)).filter(|n| (1..=32).contains(n)) else {
                return clarify("Use a minimum width of 1 to 32 digits.");
            };
            if width.replace(size).is_some() {
                return clarify("Give a single minimum width.");
            }
            continue;
        }
        if !word.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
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
        return clarify(
            "I can format an unsigned number without truncating it. Do you need a particular signed width or byte order?",
        );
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
        (
            format!(
                "let n = {n}_u32;\nprintln!(\"{{}} {{}} {{}} {{}}\", dec(n), hex(n), bin(n), oct(n));"
            ),
            format!("{n} {n:X} {n:b} {n:o}"),
        )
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
        [a] => {
            let labels = phase_labels(words, &[(a.start, a.end)]);
            if labels.as_deref() != Some(&["both"]) {
                return clarify(NEED_PHASES);
            }
            (a.ms, a.ms, " Using that interval for each phase.")
        }
        [a, b] => {
            let labels = phase_labels(words, &[(a.start, a.end), (b.start, b.end)]);
            match labels.as_deref() {
                Some(["on", "off"]) => (a.ms, b.ms, ""),
                Some(["off", "on"]) => (b.ms, a.ms, ""),
                _ => return clarify(NEED_PHASES),
            }
        }
        _ => unreachable!(),
    };
    let code = format!(
        "for _ in 0..{n} {{\n    board.led.on();\n    wait_ms({on});\n    board.led.off();\n    wait_ms({off});\n}}"
    );
    let elapsed = (u64::from(on) + u64::from(off)) * u64::from(n);
    reply(
        "Blinking a number of times",
        "coach-blink",
        Manner::Code,
        format!(
            "{n} {}. On {on} ms, off {off} ms. Total programmed wait: {elapsed} ms.{assumption} This blocks during each wait.",
            if n == 1 { "flash" } else { "flashes" }
        ),
        code,
        "choosing-and-repeating",
        true,
    )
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
        return board_note(
            cx,
            "This version targets ESP with an established Wi-Fi stack. Which network interface and socket library do you have?",
        );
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
    reply(
        "WebSocket telemetry: the sampling stage",
        "coach-socket",
        Manner::Radio,
        format!(
            "{}: send one 4-byte, big-endian u32 sample every {interval} ms. In a browser use binaryType = 'arraybuffer' and new DataView(event.data).getUint32(0, false). This is an adapter, not a complete Wi-Fi client or server. The last line is illustrative. Use a bounded send queue and reconnect on errors. Which sensor, WebSocket library and client/server role are you using?",
            cx.board.name
        ),
        code,
        "lab-ws-graph",
        false,
    )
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
        | "ask/coach-resize" | "ask/coach-relight" | "ask/coach-reband" | "ask/coach-restable"
        | "ask/how-blink" | "ask/how-blink-own" | "ask/how-blink-times" | "ask/how-press-blinks"
        | "ask/wish-moment" | "ask/wish-state" | "ask/wish-level" | "ask/wish-time" | "ask/wish-reading"
        | "ask/wish-follow" | "ask/wish-set" | "ask/wish-strip" | "ask/wish-count" | "ask/wish-hour" | "ask/wish-until" | "ask/wish-sleep" => {}
        _ => return None,
    }
    // What waits until something is so leaves its loop.
    whole_sketch(&answer.more, board, answer.voice.as_deref() == Some("ask/wish-until"))
}

/// A few lines as a whole sketch: the frame, the board that is started, and the lines inside main. Nothing where that
/// would not be Rust. `is_left` says that the last loop of the lines ends.
pub(super) fn whole_sketch(body: &str, board: &crate::boards::Board, is_left: bool) -> Option<super::Practice> {
    if !board.can_build() || !crate::project::has_kit(board) || body.trim().is_empty() {
        return None;
    }
    let binding = if body.contains("board.") {
        "mut board"
    } else {
        "_board"
    };
    let mut code = format!(
        "//! Lia practice for {}. Check the wiring and press Verify.\n#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\n\n#[entry]\nfn main() -> ! {{\n    let {binding} = Board::start();\n",
        board.name
    );
    for line in body.lines() {
        if !line.is_empty() {
            code.push_str("    ");
        }
        code.push_str(line);
        code.push('\n');
    }
    // And so does what reads once. Then nothing goes round any more.
    let is_left = is_left || body.contains("break;  // once is enough");
    // Behind a sleep the program begins again, and nothing stands there.
    let goes_on = body.lines().any(|line| line == "loop {") && !is_left || body.contains("deep_sleep(");
    if !goes_on {
        code.push_str("    // Keep the result. Do not repeat the exercise.\n    loop {\n        wait_ms(1000);\n    }\n");
    }
    code.push_str("}\n");
    syn::parse_file(&code).ok()?;
    Some(super::Practice {
        board_id: board.id,
        code,
    })
}

// Echo only quantities bound to a known role. This is explanatory: do not feed
// approximate rephrasings, missing intervals or guessed labels to a builder.
fn quantities_in_words(words: &[String]) -> Option<Answer> {
    let has = |list: &str| {
        list.split_ascii_whitespace()
            .any(|t| words.iter().any(|w| w == t))
    };
    if has(
        "not or nor instead except minus negative neither double triple twice percent per-minute",
    ) {
        return None;
    }
    let explain = |title, body| Answer::new(title, body).in_the_manner(Manner::Look);
    if has("mean average averaging") && has("current this it") && !has("excluding without omit") {
        let mut history = words.windows(3).filter_map(|w| {
            if matches!(w[0].as_str(), "previous" | "prior" | "preceding")
                && matches!(w[2].as_str(), "samples" | "values" | "readings")
            {
                cardinal(&w[1]).filter(|n| *n > 0 && *n < 1000)
            } else {
                None
            }
        });
        if let (Some(n), None) = (history.next(), history.next()) {
            return Some(explain(
                "A moving average",
                format!(
                    "Including the current reading and {n} earlier readings means a window of readings with {} samples. Add the newest, remove the oldest when full, and divide the sum by the number stored so far. Which sampling interval should I use?",
                    n + 1
                ),
            ));
        }
    }
    let mut per_second = Vec::new();
    for (i, clause) in words.windows(4).enumerate() {
        if clause[2] != "per" || clause[3] != "second" || i > 0 && cardinal(&words[i - 1]).is_some()
        {
            continue;
        }
        let role = match clause[1].as_str() {
            "measurements" | "samples" | "readings" => "sample",
            "reports" | "updates" | "prints" => "report",
            "cycles" | "flashes" | "blinks" => "cycle",
            _ => continue,
        };
        let rate = cardinal(&clause[0]).filter(|n| *n > 0)?;
        per_second.push((role, rate));
    }
    if let [(a, x), (b, y)] = per_second.as_slice() {
        if matches!((*a, *b), ("sample", "report") | ("report", "sample"))
            && 1000 % x == 0
            && 1000 % y == 0
            && words.iter().filter(|w| *w == "per").count() == 2
        {
            return Some(explain(
                "Two independent rates",
                format!(
                    "Keep separate timers: {a} every {} ms ({x} per second), {b} every {} ms ({y} per second). Check both on every loop pass. Should a report send the latest measurement or a buffer?",
                    1000 / x,
                    1000 / y
                ),
            ));
        }
    }
    if let [("cycle", rate)] = per_second.as_slice() {
        if has("light lamp led") && 500_000 % rate == 0 {
            return Some(clarify(&format!(
                "I read {rate} Hz, so an equal on/off split uses {} microseconds per phase. Is equal duty correct, and should the light stop off at the end of the requested duration?",
                500_000 / rate
            )));
        }
    }
    for (i, part) in words.windows(2).enumerate() {
        let (amount, ms) = match part[0].as_str() {
            "half" => ("0.5", 500),
            "quarter" => ("0.25", 250),
            _ => continue,
        };
        if i > 0 && (cardinal(&words[i - 1]).is_some() || words[i - 1] == "and") {
            continue;
        }
        if matches!(part[1].as_str(), "hz" | "hertz") && has("blink flashes light led") {
            return Some(clarify(&format!(
                "That is {amount} Hz. This helper takes a whole frequency in Hz. Would you like an explicit interval of {} ms per phase for equal on and off times?",
                500_000 / ms
            )));
        }
        if part[1] == "second" {
            if has("pause gap delay") && has("pulses flashes blinks") {
                return Some(clarify(&format!(
                    "That pause is {ms} ms. How long should the on and off phases last, and is the pause the off time or a gap after the whole sequence?"
                )));
            }
            if has("websocket websockets") && has("every interval") {
                return Some(clarify(&format!(
                    "The interval is {ms} ms ({ms} milliseconds). Which board, sensor and networking library should send the WebSocket message?"
                )));
            }
        }
    }
    None
}

/// Last chance after a lesson, exact note, program and direct calculation
/// have all declined. These are explanations or questions, never edits or
/// implied hardware support. A topic label alone isn't enough evidence.
/// Round 10: a confident coaching topic. Its own guide answer comes before general
/// retrieval, which used to answer "end after the on-board lamp has flashed four times"
/// with where the board's light is.
pub(super) fn confident_topic(text: &str) -> bool {
    let (topic, score) = route(text);
    topic != "other" && score >= SURE_OF_A_TOPIC
}

const SURE_OF_A_TOPIC: f64 = 0.3;

/// Round 10: the notes that belong to each coaching topic. In a near tie between notes,
/// a confident router's topic decides: "just a capacitor to debounce a button" is about
/// debouncing, not about the capacitor beside a chip.
pub(super) fn topic_notes(text: &str) -> &'static [&'static str] {
    topic_notes_from(text, SURE_OF_A_TOPIC)
}

/// The same with another bar: a second sign beside one that is nearly sure by itself need not be as strong.
pub(super) fn topic_notes_from(text: &str, least: f64) -> &'static [&'static str] {
    let (topic, score) = route(text);
    if score < least {
        return &[];
    }
    match topic {
        "debounce" => &["debounce"],
        "tally" => &["how-count-presses"],
        "smooth" => &["how-average", "noise"],
        "hysteresis" => &["how-threshold"],
        "timer" => &["millis-pattern", "how-every"],
        "station" => &["how-every", "millis-pattern"],
        "blink" => &["how-blink-times", "how-blink"],
        "burst" => &["how-blink-times", "millis-pattern"],
        "pixel" => &["neopixel", "how-color"],
        "dht" => &["how-temperature"],
        "amps" => &["how-measure-current"],
        "base" => &["format", "hex-binary", "how-four-bases"],
        "adc-scale" => &["raw-to-volts", "adc", "how-read-knob"],
        "stream" => &["websocket"],
        _ => &[],
    }
}

/// Whether a quantity is turned into another unit here, to its last figure: then nobody else does it.
pub(super) fn turns(text: &str) -> bool {
    units::convert(text).is_some_and(|answer| answer.manner == Manner::Count)
}

/// Only the answers that belong to the routed topic, without the general rules.
pub(super) fn guide_topic(text: &str) -> Option<Answer> {
    guide_with(text, true)
}

pub(super) fn guide(text: &str) -> Option<Answer> {
    guide_with(text, false)
}

fn guide_with(text: &str, topical_only: bool) -> Option<Answer> {
    let words = tokens(text);
    let has = |terms: &str| {
        terms
            .split_ascii_whitespace()
            .any(|term| words.iter().any(|w| w == term))
    };
    let (topic, _) = route(text);
    // Round 27: with its lines, as she gives every note. They had been left out here since Round 8.
    let note = |key: &str| crate::answers::find(key).map(super::note_answer);
    // Round 27: a note with its lines, and under it what the question asks besides.
    let beside = |key: &str, words: &str| {
        let mut answer = super::note_answer(crate::answers::find(key)?);
        answer.also = words.to_string();
        Some(answer)
    };
    if topical_only {
        return topical(topic, &has, &note).filter(|_| !more_than_one_light(&words));
    }
    if has("serial") && has("monitor console") && has("blank empty nothing silent") {
        return beside(
            "monitor-empty",
            "Verify builds a sketch but does not upload it. Check which sketch is running, that the monitor has the right port, and that the program actually prints. Try a repeated message in case the first went by before you opened the monitor.",
        );
    }
    if has("result") && has("option") && has("differ different difference compare vs versus") {
        return beside(
            "result",
            "Option<T> is Some(value) or None. Result<T, E> is Ok(value) or Err(error). Use Result if the caller needs the reason a conversion failed. Turning an error into None loses that reason.",
        );
    }
    if topic == "decimal"
        && has("tenths temperature.dec dec")
        && has("float wrapper multiplication method helper degrees calculation arithmetic")
    {
        let mut answer = begun("Print or calculate?", "coach-decimal").in_the_manner(Manner::Look);
        answer.also = "The free dec helper formats a value for display. On a Tenths reading, the .dec() method returns f32 for arithmetic, in units rather than tenths.".into();
        return Some(answer);
    }
    if has("websocket websockets") && has("measurement reading readings sample adc analog data") {
        return Some(clarify(
            "A WebSocket can carry readings, but the timer alone cannot open a connection. Which board and network library, which end is the client, and what message and interval do you need?",
        ));
    }
    if has("samples measurements readings measure collect")
        && has("reports report log publish independently")
        && has("every per intervals independently")
    {
        let mut answer = note("how-every")?;
        answer.also = "Keep separate timers for measuring and reporting or flashing. Each pass checks both. For events per second, divide 1000 by the rate to get milliseconds per event. Decide whether a report sends the latest value or a buffer of samples.".into();
        return Some(answer);
    }
    // The questions of these topics are about the one light a program here blinks.
    if matches!(topic, "blink" | "burst" | "frequency") && more_than_one_light(&words) {
        return None;
    }
    topical(topic, &has, &note)
}

/// The answers that belong to one routed topic.
fn topical(
    topic: &str,
    has: &dyn Fn(&str) -> bool,
    note: &dyn Fn(&str) -> Option<Answer>,
) -> Option<Answer> {
    // She says a line of hers that fits, and the explanation stands under it. Until Round 27 she was silent here.
    let spoken = |title: &str, name: &str, words: &str| {
        let mut answer = begun(title, name).in_the_manner(Manner::Look);
        answer.also = words.to_string();
        Some(answer)
    };
    match topic {
        "timer"
            if has("blocking responsive polling background")
                && has("lamp blinker switch button key led heartbeat") =>
        {
            note("how-every")
        }
        "debounce"
            if has("switch contact buttons button contacts press")
                && has("edges stable accepting bounce chatter") =>
        {
            note("debounce")
        }
        "tally"
            if has("hits presses press activations button")
                && has("count once cumulative total") =>
        {
            let mut answer = note("how-count-presses")?;
            answer.also = "For a bouncing input, confirm a stable change first. Increment only on the change to pressed, never on release or on every poll while held.".into();
            Some(answer)
        }
        "hysteresis"
            if has("analog voltage threshold") && has("band release thresholds chatter") =>
        {
            note("how-threshold")
        }
        "smooth"
            if has("reading readings analog conversions noisy")
                && has("mean average averaging") =>
        {
            spoken(
                "A moving average",
                "coach-window",
                "Keep the latest window of readings. Add the new value to a wide sum and remove the value that leaves. Divide by the number actually stored, not by a full window during startup. Including the current sample takes one more slot than the number of previous readings. What sample interval should the program use?",
            )
        }
        "amps" if has("current meter") && has("milliamps milliamperes rounding") => spoken(
            "Keep the sign before rounding",
            "coach-current",
            "A small signed current can become zero when truncated to whole milliamps. Inspect the signed reading at higher resolution before rounding. Which sensor and shunt are you using?",
        ),
        "base" if has("hex hexadecimal binary octal") && has("padding zero-padded padded") => {
            Some(clarify(
                "Which unsigned integer should I print, and what minimum width in digits? Padding does not truncate a larger value.",
            ))
        }
        "adc-scale"
            if has("digital raw unsigned")
                && has("volts voltage millivolts")
                && has("scale reference") =>
        {
            // Her note has the sum and the lines for it.
            crate::answers::find("raw-to-volts").map(super::note_answer)
        }
        "pixel" if has("rgb neopixel ws2812") && has("color yellow red blue green") => {
            Some(clarify(
                "Which addressable pixel and pin are connected, and what channel levels and brightness do you want? A single-color board LED cannot mix colors.",
            ))
        }
        "frequency" if has("cycles hertz hz") && has("light led lamp") => Some(clarify(
            "Give the numeric frequency in Hz and duration in seconds or milliseconds. Is the light on for half of each cycle?",
        )),
        "blink" | "burst"
            if has("flashes flashed pulses sequence") && has("light led lamp high low pulses") =>
        {
            Some(clarify(
                "How long should each on and off phase last, and should the light stop off after the last pulse? For concurrent input, which button action is needed?",
            ))
        }
        _ => None,
    }
}

/// Round 24: "make the led of the pico blink every 500 ms" got "Check the board" and no line, for another board stood at
/// the top of the window. The lines are the same on every board Liyab builds for, so they are given for the one that is
/// named, and what has to be chosen first is said beside them. She stops only at a board she builds nothing for.
pub(super) fn compose(text: &str, cx: &Context<'_>) -> Option<Answer> {
    let board = pins::meant(text, cx.board);
    let there = Context { board, source: cx.source, help: cx.help, problem: cx.problem, lesson: cx.lesson };
    let mut answer = compose_here(&with_plain_rates(&pins::with_names_in_one(text)), &there)?;
    if answer.more.is_empty() {
        if board.id != cx.board.id {
            answer.also = answer.also.replacen("Selected: ", "", 1);
        }
    } else {
        answer.also = pins::with_a_word_on_the_board(&answer.also, text, cx.board);
    }
    Some(answer)
}

/// Require evidence for every supported task. A trained label is never permission
/// to invent a pin, network connection, requested sample rate or numeric value.
fn compose_here(text: &str, cx: &Context<'_>) -> Option<Answer> {
    let words = tokens(text);
    let any = |set: &[&str]| words.iter().any(|w| set.contains(&w.as_str()));
    // "The volatile keyword for button debounce" asks for the word, and for no program.
    if any(&["volatile", "keyword"]) {
        return None;
    }
    if !text.contains(['/', '+', '='])
        && !text
            .as_bytes()
            .windows(2)
            .any(|w| matches!(w[0], b'-' | b',') && w[1].is_ascii_digit())
    {
        if let Some(explanation) = quantities_in_words(&words) {
            return Some(explanation);
        }
    }
    // Disambiguate non-electrical meanings before broad note retrieval.
    // A camera lesson or an ADC recipe does not perform visual counting.
    if any(&["camera", "cameras", "picture", "footage", "video"])
        && any(&["cars", "vehicles", "trucks", "pedestrians", "traffic"])
        && any(&["count", "counter", "counting", "detect", "track"])
    {
        return Some(clarify(
            "I cannot inspect a camera or count vehicles here. Are you asking about camera capture or a separate tracking and counting program? Which hardware and input format?",
        ));
    }
    if any(&["camera", "cameras", "image"])
        && any(&["resolution", "pixels"])
        && !any(&["adc", "analog", "led", "neopixel"])
    {
        return Some(clarify(
            "Image resolution is width by height in pixels. Which camera, capture mode and driver are you using?",
        ));
    }
    if any(&["map", "atlas"])
        && any(&["scale", "full-scale"])
        && !any(&[
            "adc",
            "voltage",
            "analog",
            "volts",
            "count",
            "code",
            "reference",
            "converter",
            "raw",
            "mv",
            "vref",
            "pin",
            "pins",
        ])
    {
        return Some(Answer::new("Scale of a map", "I can't determine a map scale from that question. I need the map and a known distance.").in_the_manner(Manner::Unknown));
    }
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
    if any(&["dht11"]) && any(&["i2c", "spi", "address", "sda", "scl"]) {
        return Some(Answer::new("DHT11 data pin", "A bare DHT11 uses a timed digital signal on a GPIO. It has no I2C address or SPI clock. Use the DHT11 timing and data format, not a DHT22 example. Check the module if it has a bridge.").in_the_manner(Manner::Look));
    }
    if any(&["milliamps", "ma"])
        && normalized.contains("microamps")
        && any(&["zero", "round", "rounded"])
        && !has_number
    {
        return Some(Answer::new("Keep the unrounded reading", "A nonzero reading below one milliamp in magnitude can truncate to zero whole milliamps. Compare signed microamps before division by 1000. A missing reading is different from zero.").in_the_manner(Manner::Look));
    }
    if any(&["count", "counting"])
        && any(&["activations", "presses", "press"])
        && any(&["button", "key"])
        && any(&["without", "excluding", "exclude"])
        && any(&["release", "releases"])
        && !has_number
        && !any(&["blink", "reset", "hold"])
    {
        return Some(Answer::new("Count a stable press", "After debounce, increment the total only on a transition from released to pressed. Keep the total outside the loop. A release enables the next press but never adds to the total.").in_the_manner(Manner::Look));
    }
    if any(&["dht22", "dht"]) && any(&["i2c", "spi", "address", "sda", "scl"]) {
        let mut answer = super::kit_answer("Dht", true)?;
        answer.title = "DHT: one data pin, not an SPI or I2C device".into();
        answer.also = "A bare DHT11 or DHT22 uses its own timed digital signal. It has no I2C address or SPI chip select. If your module includes a separate bridge, check the module model first.".into();
        answer.lesson = Some("lab-dht-driver");
        answer.put = false;
        return Some(answer);
    }
    if let Some(converted) = units::convert(text) {
        return Some(converted);
    }
    if any(&["set"])
        && any(&["bits"])
        && any(&["count", "counting", "many"])
        && any(&["u32", "unsigned", "integer", "rust"])
        && !any(&["adc", "format"])
    {
        return Some(Answer::new("Count the one bits", "On a Rust integer, x.count_ones() returns the number of set bits as u32. It does not change x. For example, binary 1011 has three one bits.").in_the_manner(Manner::Look));
    }
    if any(&["dht22"])
        && any(&["second", "seconds"])
        && any(&["readings", "samples", "measurements"])
        && any(&["per", "times"])
    {
        return Some(clarify(
            "Allow at least two seconds between fresh DHT22 measurements. Faster reports can only repeat the last value. What sampling and reporting intervals do you need?",
        ));
    }
    if any(&["half"])
        && any(&["period", "cycle"])
        && !any(&["for", "seconds", "ms", "duty", "percent"])
    {
        if let [value, unit] = words
            .iter()
            .filter(|w| {
                w.starts_with(|c: char| c.is_ascii_digit() || c == '-')
                    || matches!(w.as_str(), "hz" | "hertz")
            })
            .map(String::as_str)
            .collect::<Vec<_>>()
            .as_slice()
        {
            if matches!(*unit, "hz" | "hertz") && !text.contains(['/', '+', ',']) {
                if let Some(rate) = unsigned(value).filter(|r| *r > 0 && 500_000 % r == 0) {
                    return Some(Answer::new("Half a cycle", format!("At {rate} Hz, half a period is {} microseconds. Divide 500000 by the frequency in Hz. For equal on and off times use that interval for each phase.", 500_000 / rate)).in_the_manner(Manner::Look));
                }
            }
        }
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
        "print",
        "write",
        "show",
        "display",
        "convert",
        "format",
        "output",
        "represent",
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
    // "With 3 decimal places" asks for no other base.
    let of_a_fraction = words.windows(2).any(|pair| pair[0] == "decimal" && matches!(pair[1].as_str(), "place" | "places" | "point" | "points" | "digit" | "digits"));
    if display && radix && has_number && !of_a_fraction && !any(&["i2c", "wire", "rgb", "neopixel"]) {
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
        "pulses",
    ]);
    let analog = any(&["analog", "potentiometer", "adc", "knob", "voltage"]);
    let web = any(&["websocket", "websockets"])
        && any(&[
            "send", "stream", "push", "publish", "transmit", "readings", "sampling",
        ]);
    if blink_word && more_than_one_light(&words) {
        return None;
    }
    let n = count(&words);
    let rate = words
        .iter()
        .any(|w| w.ends_with("hz") || w.ends_with("hertz"))
        && (blink_word || pixel || any(&["led", "light"]))
        && !web;
    // A board that Liyab builds nothing for is a matter of the notes: they know what can be done there.
    if crate::boards::all().iter().any(|board| !board.can_build() && board.id.len() >= 6 && words.iter().any(|word| word == board.id)) {
        return None;
    }
    if any(&["pico"]) && (blink_word || pixel || analog) && (normalized.contains("pico w") || normalized.contains("pico 2")) {
        return Some(board_note(
            cx,
            "Liyab builds nothing for the Pico W and the Pico 2 yet. The light of a Pico W hangs on its Wi-Fi part, and a Pico 2 is another chip: a program for the first Pico helps neither.",
        ));
    }
    // Round 23: "blink pin 5", "blink led 5s" and "blink 3 times when I press the button" lack nothing.
    if let Some(answer) = lights::solve(text, &words, cx) {
        return Some(answer);
    }
    // "To stay on once" counts no flashes.
    if !blink_word
        && n.is_some_and(|times| times > 1)
        && any(&["lamp", "light", "led"])
        && any(&["on", "off"])
        && any(&["stay", "stop", "dark", "end"])
    {
        return Some(clarify(
            "How long should the light stay on and off for each flash? I can leave it off at the end.",
        ));
    }
    if blink_word && (n.is_some() || has_number || rate) {
        let explicit_pin = words.iter().any(|word| {
            ["gpio", "gp", "pin"].iter().any(|prefix| {
                word.strip_prefix(prefix)
                    .is_some_and(|suffix| unsigned(suffix).is_some())
            })
        });
        if explicit_pin || any(&["gpio", "pin", "external"]) && !analog {
            return Some(clarify(
                "This blink uses the board light, not a custom pin. Which output and active level are wired?",
            ));
        }
        if counts(&words).nth(1).is_some() || (n.is_some() && rate) {
            return Some(clarify(
                "Give a single flash count with phase times, or a frequency and duration. I won't discard a count.",
            ));
        }
        if any(&["percent", "brightness", "dim", "duty", "pwm"]) {
            return Some(clarify(
                "Brightness and duty cycle are separate from the blink rate. What brightness and on/off times do you need?",
            ));
        }
        if n.is_some() && (pixel || COLORS.iter().any(|(name, _)| any(&[*name]))) {
            return Some(clarify(
                "This counted blink uses the board light. Which color and pixel should it control?",
            ));
        }
    }
    // Generic sensor questions used to be sent to a particular current
    // sensor solely because the reference note shares a few words.
    if any(&["sensor", "sensors"])
        && any(&["read", "measure", "connect", "wire", "sample"])
        && words.iter().all(|w| {
            matches!(
                w.as_str(),
                "a" | "an"
                    | "the"
                    | "my"
                    | "i"
                    | "do"
                    | "can"
                    | "how"
                    | "please"
                    | "to"
                    | "you"
                    | "read"
                    | "measure"
                    | "wire"
                    | "sample"
                    | "connect"
                    | "sensor"
                    | "sensors"
                    | "this"
                    | "board"
            )
        })
    {
        return Some(clarify(
            "Which sensor model and interface are you using? For example, is it an analog signal or a digital bus?",
        ));
    }
    if blink_word
        && (any(&["keyboard", "keypad"]) || any(&["key"]) && any(&["serial", "usb", "type"]))
    {
        return Some(clarify(
            "Which input do you mean: a board button, a keypad or a key sent from the computer?",
        ));
    }
    if let Some(answer) = planner::solve(text, &words, cx, intent) {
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
        None => {
            return Some(clarify(
                "Use positive whole milliseconds or seconds to three decimal places. I will not round or change an unsupported interval.",
            ));
        }
    };
    if web {
        return Some(telemetry(cx, &durations));
    }
    if let Some(times) = n {
        if times == 3 && durations.is_empty() {
            return None;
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
        review("original", "intent", CORPUS, 33, 33);
    }

    #[test]
    fn round27_a_rate_in_words_is_a_rate() {
        for (said, meant) in [
            ("Make the indicator blink at a quarter hertz for exactly one minute", "Make the indicator blink at a 0.25 hz for exactly 60 seconds"),
            ("blink the led at half a hertz for 20 seconds", "blink the led at 0.5 hz for 20 seconds"),
            ("Run the onboard light at fifty cycles per second for 400 milliseconds", "Run the onboard light at 50 hz for 400 milliseconds"),
            ("flash the lamp 5 times a second for 2 minutes", "flash the lamp 5 hz for 120 seconds"),
            ("blink at 2 Hz for a minute", "blink at 2 Hz for 60 seconds"),
            ("blink the led twice a second", "blink the led 2 hz"),
            ("toggle the led 10 times a second", "toggle the led every 100 ms"),
            ("Transmit one sample every half second over web sockets", "Transmit one sample every 500 ms over web sockets"),
        ] {
            assert_eq!(with_plain_rates(said), meant, "{said}");
        }
        // One of the two is missing, or the words are about something else.
        for said in [
            "read the sensor 3 times a second",
            "turn the light on for five minutes",
            "read the sensor every half second",
            "how do I wait for a minute",
            "one of the cycles per second",
            "print the time at half past ten for 5 seconds",
        ] {
            assert_eq!(with_plain_rates(said), said);
        }
        assert_eq!([thousandths("2"), thousandths("0.25"), thousandths(".5"), thousandths("two")], [Some(2000), Some(250), Some(500), Some(2000)]);
        assert_eq!([thousandths("0.1234"), thousandths("a"), thousandths("1."), thousandths("4294968")], [None, None, None, None]);
    }

    /// Round 24: the board that is named is the one that is meant, and what has to be chosen first is said.
    #[test]
    fn round24_the_lines_are_for_the_board_that_is_named() {
        for (query, board) in [
            ("Blink 5 times on the Pico.", "Raspberry Pi Pico"),
            ("make the led of the pico blink every 500 ms", "Raspberry Pi Pico"),
            ("write blink on pico led toggle 500ms", "Raspberry Pi Pico"),
            ("blink the led 5 times on the esp32-s3", "ESP32-S3-DevKitC-1"),
            ("blink the light 3 times on the blue pill", "STM32 Blue Pill (STM32F103C8)"),
            ("Blink four times every 100 ms on my Pico", "Raspberry Pi Pico"),
        ] {
            let answer = ask_for(query, "esp32-c3-supermini");
            let first = format!("You named the {board}: choose it at the top before you build this.");
            assert!(!answer.more.is_empty() && answer.also.ends_with(&first), "{query}: {answer:?}");
            // Nothing is made into a sketch before the board is chosen.
            assert!(answer.practice.is_none(), "{query}");
        }
        let there = ask_for("Blink 5 times on the Pico.", "pico");
        assert!(there.practice.is_some() && !there.also.contains("You named"), "{there:?}");
        assert!(!ask_for("blink the led 5 times on my esp32-c3", "esp32-c3-devkitm-1").also.contains("You named"));
        assert!(ask_for("blink the led 5 times on my esp32-c3", "rp2040-zero").also.contains("You named the ESP32-C3 Super Mini"));
        // Liyab builds nothing for these, and no program is made that would not help there.
        for query in ["blink the led of my pico w every 500 ms", "blink 5 times on the pico 2"] {
            let answer = ask_for(query, "esp32-c3-supermini");
            assert!(answer.practice.is_none() && !answer.more.contains("board."), "{query}: {answer:?}");
        }
        // Where nothing but the name of such a board is in the way, that is said first and the lines are for the chosen one.
        for (query, name) in [("blink the led on a digispark", "Digispark"), ("blink led on esp8266", "ESP8266 NodeMCU"), ("blink led on arduino uno", "Arduino Uno")] {
            let answer = ask_for(query, "esp32-c3-supermini");
            assert!(!answer.more.is_empty() && answer.also.contains(&format!("You named the {name}, and ")), "{query}: {answer:?}");
        }
        // A trouble is no wish for a program.
        for query in ["Pico not blinking pin 16", "blink led on pin 5 not working"] {
            assert!(ask_for(query, "esp32-c3-supermini").practice.is_none(), "{query}");
        }
        // A red LED on a pin is dimmed, whatever the light of the board can do.
        let red = ask_for("dim the red led to 50 percent brightness", "esp32-c3-supermini");
        assert!(red.more.contains("Light::at(") && red.more.contains("brightness(50)"), "{red:?}");
    }

    /// Round 22: three strangers asked for two lights that blink "at once", and got one light that flashes once.
    #[test]
    fn round22_two_lights_and_at_once_make_no_single_flash() {
        let more = |query: &str| more_than_one_light(&tokens(query));
        for query in [
            "how do i blink two leds at once",
            "what if i want two leds to blink at once?",
            "How to blink 2 led strips without delay",
            "code for two led flash at same time",
            "make both lights blink",
            "blink a second led",
            "how do I make the other lamp flash",
            "blink two red leds",
        ] {
            assert!(more(query), "{query}");
            let answer = ask_for(query, "esp32-c3-supermini");
            // Round 24: a program with both of them is right, and one with a single flash is not.
            let has_both = answer.practice.is_none() || answer.more.contains("PIN_B");
            assert!(answer.voice.as_deref() != Some("ask/coach-blink") && has_both, "{query}: {answer:?}");
        }
        for query in [
            "two LED flashes with a 200 ms gap",
            "blink the led twice",
            "led on for 2 seconds, then the light goes dark",
            "blink 5 times led",
            "every second the light blinks",
        ] {
            assert!(!more(query), "{query}");
        }
        // "The first one flashes" counts nothing, and "once" does.
        assert_eq!(count(&tokens("make the other one wait while the first one flashes")), None);
        assert_eq!(count(&tokens("do both things at once")), None);
        assert_eq!(count(&tokens("blink the light twice as fast")), None);
        assert_eq!(count(&tokens("blink the light twice")), Some(2));
        let once = ask_for("flash the led once", "esp32-c3-supermini");
        assert!(once.also.starts_with("1 flash. On"), "{once:?}");
    }

    /// Round 9: the three Round 8 misses, now regression cases rather than evidence.
    #[test]
    fn round8_misses_route_by_the_written_definitions() {
        for (query, wanted) in [
            ("I want 50 measurements per second but only two reports per second", "station"),
            ("The input chatters for a few milliseconds at each press, how do I filter it?", "debounce"),
            ("Give me a short power-on pattern of six LED flashes with a quarter second pause", "blink"),
        ] {
            assert_eq!(route(query).0, wanted, "{query}");
        }
    }

    /// Round 9 cues are added beside the earlier ones and only for the intent router,
    /// so that the earlier fits can be replayed by removing every "@9:" term.
    #[test]
    fn round9_cues_are_additive_and_scoped_to_the_intent_router() {
        let query = "my switch chatters every time I press it";
        let with = features(query, true);
        let without = features(query, false);
        assert!(with.contains("@9:contacts") && with.contains("@9:edge-noise"));
        assert!(without.iter().all(|term| !term.starts_with("@9:")));
        // The remedy is not a symptom: a counter of debounced presses stays a counter.
        assert!(!features("add one for every debounced button press", true).contains("@9:edge-noise"));
        assert_eq!(stated_rates(&tokens("sample 100 times per second and print 4 times per second")), 2);
        assert_eq!(stated_rates(&tokens("blink at 2 Hz for 10 seconds")), 1);
        assert!(counted_events(&tokens("six LED flashes with a quarter second pause")));
        assert!(!counted_events(&tokens("blink for two seconds")));
        assert!(!counted_events(&tokens("two seconds of flashes")));
        assert_eq!(inflected("chatters"), Some("debounce"));
        assert_eq!(inflected("reported"), Some("report"));
        assert_eq!(inflected("pass"), None);
    }

    /// Round 10: a newer cue may supersede older ones. Only the current fit leaves the older
    /// terms out; the features keep every term, so each earlier fit still replays.
    #[test]
    fn round10_superseded_cues_and_reviewed_labels() {
        let counted = "five LED flashes with a 200 ms gap while checking a switch";
        let all = features(counted, true);
        assert!(all.contains("@10:counted-async") && all.contains("@periodic-async"), "{all:?}");
        let kept = effective(all.clone());
        assert!(!kept.contains("@periodic-async") && !kept.contains("@7:key-loop"), "{kept:?}");
        assert!(kept.is_subset(&all) && kept.contains("@10:counted-async"));
        // Without the newer cue nothing is taken out.
        let periodic = features("keep the LED flashing with a 200 ms gap while checking a switch", true);
        assert!(!periodic.contains("@10:counted-async"));
        assert_eq!(effective(periodic.clone()), periodic);
        // The timing and revision routers never see a Round 10 term.
        assert!(features(counted, false).iter().all(|term| !term.starts_with("@10:")));
        // The one-factor pairs of the Round 10 specifications.
        for (query, wanted) in [
            ("send a short high and low pattern five times while watching the button", "burst"),
            ("send a short high and low pattern five times", "blink"),
            (counted, "burst"),
            ("five LED flashes with a 200 ms gap", "blink"),
            ("keep the LED flashing with a 200 ms gap while checking a switch", "timer"),
            ("my switch bounced three times on one press", "debounce"),
            ("count three presses of my switch", "tally"),
        ] {
            assert_eq!(route(query).0, wanted, "{query}");
        }
        // Reviewed corrections: two burst rows are blink, the microsecond one stays a burst.
        assert_eq!(
            corrected_label("intent", "burst", "timed LED pattern with unequal high and low phases"),
            Some("blink")
        );
        assert_eq!(corrected_label("intent", "burst", "output a bounded train of timed flashes"), Some("blink"));
        assert_eq!(corrected_label("intent", "burst", "repeat a blink with microsecond phases"), None);
        assert_eq!(corrected_label("timing", "burst", "output a bounded train of timed flashes"), None);
        // Each correction names a row of the training file with its original label.
        for line in CORRECTIONS.lines().filter(|line| !line.is_empty() && !line.starts_with('#')) {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 5, "{line}");
            let row = format!("{}\t{}", fields[1], fields[3]);
            assert!(CORPUS.lines().any(|training| training == row), "{line}");
        }
    }

    #[test]
    fn original_ten_questions_check_values_and_limits_not_just_titles() {
        let rp = "rp2040-zero";
        let c3 = "esp32-c3-supermini";
        let cases: &[(&str, &str, &[&str])] = &[
            (
                rp,
                "How do I blink the LED exactly 7 times with 125 ms on and 375 ms off?",
                &["0..7", "wait_ms(125)", "wait_ms(375)", "3500 ms"],
            ),
            (
                rp,
                "How do I set the onboard NeoPixel to dim blue on the RP2040-Zero?",
                &["GP16", "board.led.color(0, 0, 16)"],
            ),
            (
                rp,
                "How do I print 42 as uppercase hexadecimal in Liyab?",
                &["hex(42_u32)", "2A"],
            ),
            (
                c3,
                "What is the difference between meter.milAmps() and meter.microAmps()?",
                &["meter.milAmps()", "meter.microAmps()", "before rounding"],
            ),
            (
                c3,
                "Why does my INA219 show zero milliamps when I measure 700 microamps?",
                &["700 uA", "0 whole mA", "100 uA"],
            ),
            (
                c3,
                "How do I send a sensor reading every 250 milliseconds over a WebSocket from an ESP32-C3?",
                &[
                    "Every::ms(250)",
                    "send_binary",
                    "not a complete",
                    "client/server role",
                ],
            ),
            (
                c3,
                "How do I blink an LED every 250 ms without blocking the button?",
                &["Every::ms(250)", "board.button.is_pressed()", "500 ms"],
            ),
            (rp, "What does microsec() return?", &["microsec() -> u64"]),
            (
                rp,
                "What is the difference between dec(42) and temperature.dec()?",
                &["dec(42)", "temperature.dec()", "f32"],
            ),
            (
                rp,
                "What is wrong with board.led.colour(255, 0, 0)?",
                &["colour is written color"],
            ),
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
    fn every_phase_has_one_label_and_one_owner() {
        for steps in [
            "on 17ms off 53ms",
            "on for 17 ms and off for 53 ms",
            "53 ms dark, 17 ms lit",
            "off 53ms then on 17ms",
            "17ms high 53ms low",
        ] {
            let question = format!("Blink 4 times {steps}");
            let direct = ask_for(&question, "rp2040-zero");
            assert!(direct.more.contains("on();\n    wait_ms(17);"), "{steps}");
            assert!(direct.more.contains("off();\n    wait_ms(53);"), "{steps}");
            let responsive = ask_for(
                &format!("{question} while checking a button"),
                "esp32-c3-supermini",
            );
            assert!(
                responsive.more.contains("if lit { 17 } else { 53 }"),
                "{steps}"
            );
            assert!(!responsive.more.contains("wait_ms("));
        }
        for request in [
            "Flash 8 times, on 40ms on 80ms",
            "Blink twice 80us off 65us off",
            "Blink twice 10 ms and 20 ms",
            "Blink the light 7 times, 40ms on",
            "Blink 7 times at 4 Hz for 1 second",
            "Blink twice and then blink three times",
            "Blink a purple light 2 times while checking the button",
            "Blink at 1 Hz for 10 seconds with 80% brightness",
        ] {
            let answer = ask_for(request, "rp2040-zero");
            assert_eq!(
                answer.voice.as_deref(),
                Some("ask/coach-clarify"),
                "{request}"
            );
            assert!(!answer.put && answer.more.is_empty() && answer.practice.is_none());
        }
    }

    #[test]
    fn generated_blink_really_runs_the_requested_times() {
        let rp = "rp2040-zero";
        for (repeat, on, off) in [(1, 17, 80), (2, 50, 120), (7, 125, 375), (11, 60, 80)] {
            let query = format!("blink {repeat} times with {on}ms on and {off}ms off");
            let answer = ask_for(&query, rp);
            assert!(answer.put, "{query}: {}", answer.title);
            let program = format!(
                "use liyab::prelude::*;\n#[entry]\nfn main() -> ! {{\nlet mut board = Board::start();\n{}\nprintln!(\"finished\");\nloop {{ wait_ms(1000); }}\n}}",
                answer.more
            );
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
            // A reversed duty cycle would have the right total elapsed time.
            let falling: Vec<_> = trace.frames[..stop]
                .iter()
                .filter(|step| step.effect == "The light goes off")
                .map(|step| step.ms)
                .collect();
            let expected: Vec<_> = (0..repeat).map(|n| n * (on + off) + on).collect();
            assert_eq!(falling, expected);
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
        assert!(
            ask_for("blink the LED at 3 Hz for 5s", "pico")
                .more
                .is_empty()
        );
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
        // Round 24: the lines are for the board that is named, and no sketch is made before it is chosen.
        let pixel = ask_for("show a dim blue neopixel on the RP2040-Zero", "pico");
        assert!(pixel.practice.is_none() && pixel.more.contains("color(0, 0, ") && pixel.also.contains("You named the Waveshare RP2040-Zero"), "{pixel:?}");
        let ambiguity = ask_for("blink 6 times with 0.1255 seconds on", "rp2040-zero");
        assert!(!ambiguity.put && ambiguity.more.is_empty());
        let reversed = ask_for("flash 2 times with 115ms off and 25ms on", "rp2040-zero");
        assert!(reversed.more.contains("on();\n    wait_ms(25);"));
    }
}
