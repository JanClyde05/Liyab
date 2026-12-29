//! What measures a thing: "which sensor detects smoke", "how do I measure wind", "sensor for a heartbeat".
//!
//! Round 25, 28 December 2026. A note and a card are about a part, and who asks like this does not know yet which part it is. Of
//! thirty such questions she answered eight. So what can be measured stands in `answers/measures.toml` with the parts that do it,
//! and each of them leads on to its card, with its wires and its lines.

use super::wires::{is_in, plain};
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    measure: Vec<Measure>,
}

/// One thing that can be measured, and what does it.
#[derive(Deserialize)]
struct Measure {
    /// As it stands in the title: "A sensor for smoke or gas".
    of: String,
    ask: String,
    /// The names of the parts, the usual one for a beginning first.
    parts: Vec<String>,
    #[serde(default)]
    also: String,
}

struct Table {
    entries: Vec<Measure>,
    /// Each way to call what is measured, as words, the longest first.
    ways: Vec<(Vec<String>, usize)>,
}

fn table() -> &'static Table {
    static READ: OnceLock<Table> = OnceLock::new();
    READ.get_or_init(|| {
        let File { measure } = toml::from_str(include_str!("../../answers/measures.toml")).unwrap_or_else(|problem| panic!("answers/measures.toml: {problem}"));
        let mut ways: Vec<(Vec<String>, usize)> =
            measure.iter().enumerate().flat_map(|(at, one)| one.ask.split('|').map(move |way| (plain(way), at))).filter(|(way, _)| !way.is_empty()).collect();
        ways.sort_by_key(|(way, _)| std::cmp::Reverse((way.len(), way.iter().map(String::len).sum::<usize>())));
        Table { entries: measure, ways }
    })
}

/// What is to be measured, by the longest of its names in the question, and the words beside it.
fn named_in(words: &[String]) -> Option<(&'static Measure, Vec<String>)> {
    let table = table();
    table.ways.iter().find_map(|(way, at)| {
        let from = words.windows(way.len()).position(|window| window == way.as_slice())?;
        let mut rest = words.to_vec();
        rest.drain(from..from + way.len());
        Some((&table.entries[*at], rest))
    })
}

const MEASURES: &str = "measure measures measuring measured detect detects detecting sense senses sensing read reads check checks monitor track notice notices \
    know find tell record";
/// Words that say nothing more about it.
const BESIDE: &str = "how do does i can could you we to a an the my of in on at if is are it its there when whether and or for with by from that this some \
    something someone somebody get want need please help me show rust code board esp32 esp pico arduino project use using sensor sensors much many room \
    house home school lab body per now near nearby outside inside value level amount";

/// "Which sensor detects smoke", "what do I need to measure wind": who asks for a sensor and names none.
pub(super) fn which_one(question: &str, board: &Board) -> Option<Answer> {
    const TROUBLE: &str = "why wrong not dont doesnt isnt wont error broken library crate wire wires wiring connect connected pin pins value values reading readings many";
    let words = plain(question);
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    let line = format!(" {} ", words.join(" "));
    let names_a_sensor = says("sensor sensors detector detectors");
    let asks_which = says("which what best recommend suggest should need") || [" sensor for ", " sensor to ", " sensor that ", " sensors for "].iter().any(|said| line.contains(said));
    let asks_with_what = [" what do i need to ", " what do i use to ", " what can i use to ", " what should i use to ", " what measures ", " what detects ", " what senses "]
        .iter()
        .any(|said| line.contains(said))
        && says(MEASURES);
    // "Which sensor is used to detect water level": that is what a part is called as well, and the word sensor stands apart from it.
    let names_a_part = wires::parts().named_in(&words).is_some_and(|(_, rest, _)| !(names_a_sensor && rest.iter().any(|word| is_in(word, "sensor sensors"))));
    if words.len() > 16 || !(names_a_sensor && asks_which || asks_with_what) || says(TROUBLE) || names_a_part {
        return None;
    }
    meant_in(&words).map(|measure| shown(measure, board))
}

/// Which of the things that can be measured is meant. Temperature and humidity are general, and give way to what is said more
/// exactly: "a temperature sensor for an oven" is one for very high temperatures. What stands beside them has to be harmless,
/// for a sensor for a room is none for an aquarium or a nappy, and where two things are named, the question is asked back.
fn meant_in(words: &[String]) -> Option<&'static Measure> {
    const GENERAL: [&str; 2] = ["the temperature", "the humidity"];
    const AROUND: &str = "which what whats best good better cheap cheapest recommend recommended suggest should would need needs used beginner beginners starter small \
        simple easy accurate exact garden greenhouse plant plants class indoor indoors outdoor outdoors kind type buy detector detectors these those one ones station weather";
    let table = table();
    let mut found: Vec<(usize, usize, usize)> = Vec::new();
    for (way, at) in &table.ways {
        let Some(from) = words.windows(way.len()).position(|window| window == way.as_slice()) else { continue };
        if found.iter().all(|(_, other, length)| from + way.len() <= *other || other + length <= from) {
            found.push((*at, from, way.len()));
        }
    }
    let is_general = |at: usize| GENERAL.contains(&table.entries[at].of.as_str());
    let has_an_exact_one = found.iter().any(|(at, ..)| !is_general(*at));
    let mut kept: Vec<usize> = found.iter().map(|(at, ..)| *at).filter(|at| !has_an_exact_one || !is_general(*at)).collect();
    kept.sort_unstable();
    kept.dedup();
    let [one] = kept.as_slice() else { return None };
    let is_named = |place: usize| found.iter().any(|(_, from, length)| (*from..from + length).contains(&place));
    let is_harmless = words.iter().enumerate().all(|(place, word)| is_named(place) || [MEASURES, BESIDE, AROUND].iter().any(|list| is_in(word, list)));
    is_harmless.then(|| &table.entries[*one])
}

/// "How do I detect a fall": where no note is sure, the parts that do it.
pub(super) fn how_to(question: &str, board: &Board) -> Option<Answer> {
    let words = plain(question);
    let asks = words.len() <= 14 && words.iter().any(|word| is_in(word, MEASURES)) && words.iter().any(|word| is_in(word, "how can to"));
    if !asks || wires::parts().named_in(&words).is_some() {
        return None;
    }
    let (measure, rest) = named_in(&words)?;
    // "Weight on a chair" says it twice.
    let says_it_too = |word: &String| measure.ask.split('|').any(|way| way == word);
    rest.iter().all(|word| is_in(word, MEASURES) || is_in(word, BESIDE) || says_it_too(word)).then(|| shown(measure, board))
}

/// The card of the part where there is one that does it, and else a row for each.
fn shown(measure: &'static Measure, board: &Board) -> Answer {
    let parts: Vec<&'static wires::Part> = measure.parts.iter().filter_map(|name| wires::parts().find(name)).collect();
    if let [part] = parts.as_slice() {
        let mut answer = wires::shown(part, "", board);
        answer.also = [answer.also.as_str(), measure.also.as_str()].iter().filter(|said| !said.is_empty()).copied().collect::<Vec<_>>().join(" ");
        return answer;
    }
    let name = if parts.is_empty() { "measured-by-another" } else { "what-measures-it" };
    Answer {
        also: measure.also.clone(),
        related: parts.iter().map(|part| (wires::title_of(part), part.asked_for())).collect(),
        ..begun(format!("A sensor for {}", measure.of), name).in_the_manner(Manner::Wire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board() -> &'static Board {
        boards::find("esp32-c3-supermini").unwrap()
    }

    #[test]
    fn every_part_that_measures_has_a_card_and_every_way_is_said_once() {
        let table = table();
        let mut ways = BTreeSet::new();
        for (way, at) in &table.ways {
            assert!(ways.insert(way.join(" ")), "{} is said twice, the second time of {}", way.join(" "), table.entries[*at].of);
        }
        for measure in &table.entries {
            for name in &measure.parts {
                assert!(wires::parts().find(name).is_some(), "{}: there is no card of {name}", measure.of);
            }
            assert!(!measure.parts.is_empty() || !measure.also.is_empty(), "{}", measure.of);
            assert!(format!("A sensor for {}", measure.of).len() <= 44 && !measure.also.contains(['{', '}', ';']), "{}", measure.of);
            for (_, asks) in &shown(measure, board()).related {
                assert!(wires::answer(asks, board()).is_some() || measure.parts.len() == 1, "{asks}");
            }
        }
    }

    #[test]
    fn who_does_not_know_the_part_gets_its_name() {
        for (question, title) in [
            ("which sensor detects smoke", "Gas sensor: wires and code"),
            ("sensor to measure wind", "A sensor for wind"),
            ("what sensor can i use to detect a person", "A sensor for people"),
            ("which sensor for temperature", "A sensor for the temperature"),
            ("what do i need to measure body temperature", "A sensor for the temperature of a body"),
            ("which sensor detects metal", "A sensor for metal"),
            ("what sensor should i use for a parking system", "A sensor for a car"),
            ("best sensor for temperature and humidity", "A sensor for the temperature and humidity"),
            ("which temperature sensor for an oven", "Thermocouple: wires and code"),
        ] {
            assert_eq!(which_one(question, board()).map(|answer| answer.title).as_deref(), Some(title), "{question}");
        }
        for question in [
            "why does my sensor say nothing",
            "how do i connect a gas sensor",
            "which pin does the sensor go to",
            "what is a sensor",
            "which board detects smoke",
            "best humidity temperature sensor for a nappy",
            "which temperature sensor for my aquarium",
        ] {
            assert!(which_one(question, board()).is_none(), "{question}");
        }
        for (question, title) in [
            ("how do i detect a fall", "MPU6050: wires and code"),
            ("how do i measure water flow", "Water flow sensor: wires and code"),
            ("how can i sense vibration in the room", "A sensor for vibration"),
        ] {
            assert_eq!(how_to(question, board()).map(|answer| answer.title).as_deref(), Some(title), "{question}");
        }
        for question in ["how do i measure how long it takes", "how do i read a file", "how do i turn on the light when it is dark"] {
            assert!(how_to(question, board()).is_none(), "{question}");
        }
    }
}
