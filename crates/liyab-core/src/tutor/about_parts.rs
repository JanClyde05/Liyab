//! What a part is, how it works and what it needs: "how does a servo work", "is a DHT11 digital or analog", "what can I use
//! instead of a relay", "how much current does a buzzer take".
//!
//! Round 25, 28 December 2026. Every class asks these. The notes say how a part is used, and "how does a servo work" got the words
//! of its library. What stands in `answers/about-parts.toml` is one entry for each part: a few sentences on how it does it, which she
//! says, and its kind, supply, current and use, which are drawn as a small table.

use super::wires::{is_in, plain, Part};
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    about: Vec<About>,
}

#[derive(Deserialize)]
struct About {
    /// The part, by its name in `answers/wires.toml`.
    of: String,
    title: String,
    works: String,
    kind: String,
    supply: String,
    current: String,
    used: String,
    /// What can stand in its place, by the names of the parts.
    #[serde(default)]
    instead: String,
}

fn entries() -> &'static [About] {
    static READ: OnceLock<Vec<About>> = OnceLock::new();
    READ.get_or_init(|| {
        let File { about } = toml::from_str(include_str!("../../answers/about-parts.toml")).unwrap_or_else(|problem| panic!("answers/about-parts.toml: {problem}"));
        about
    })
}

/// What a question wants to know of a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wanted {
    Works,
    Kind,
    Supply,
    Current,
    Use,
    Instead,
}

/// Words that say nothing more about it.
const BESIDE: &str = "a an the is are it its of in on to for and or do does did can could please me my i we you what whats how why which when explain tell show about \
    exactly really basically simply simple words actually inside with by from at esp32 esp arduino pico board project";

/// Which of them it is, when the question asks for that and for nothing else.
fn wanted(rest: &[String]) -> Option<Wanted> {
    let says = |list: &str| rest.iter().any(|word| is_in(word, list));
    let line = format!(" {} ", rest.join(" "));
    let has = |ways: &[&str]| ways.iter().any(|way| line.contains(way));
    let only = |list: &str| rest.iter().all(|word| is_in(word, BESIDE) || is_in(word, list));
    // "How do I make it work" and "why does it not work" ask for something else.
    let of_mine = says("make get not dont doesnt wont stop stopped stops fix i my together");
    let asks_how = says("how principle principles works") || (says("inside") && says("what whats"));
    if asks_how && says("work works working function functions functioning operate operates principle principles inside") && !of_mine && only("work works working function functions functioning operate operates principle principles") {
        return Some(Wanted::Works);
    }
    if says("digital analog analogue input output inputs outputs actuator") && only("digital analog analogue input output inputs outputs device devices sensor actuator signal type kind part component give gives send sends pin") {
        return Some(Wanted::Kind);
    }
    if says("voltage volts volt supply") && !of_mine && only("voltage voltages volts volt supply many much need needs needed require requires use uses operating working take takes run runs power") {
        return Some(Wanted::Supply);
    }
    if says("current amps amperes ampere milliamps ma consumption") && !of_mine && !says("show display print") && only("current amps amperes ampere milliamps ma consumption power much need needs draw draws use uses take takes consume consumes") {
        return Some(Wanted::Current);
    }
    if has(&[" instead ", " alternative ", " alternatives ", " replace ", " replacement ", " substitute ", " dont have ", " have no ", " in place of "])
        && only("instead alternative alternatives replace replacement substitute use used take there any if dont have no place another other something else")
    {
        return Some(Wanted::Instead);
    }
    if says("use used uses purpose function application applications role do does good") && says("what whats why where") && !of_mine && only("use used uses purpose function application applications role good need needed real life circuit") {
        return Some(Wanted::Use);
    }
    None
}

/// The part a question names, what stands in the book about it, and what is wanted.
fn asked(question: &str) -> Option<(&'static Part, &'static About, Wanted)> {
    let words = plain(question);
    if words.len() > 16 {
        return None;
    }
    let (part, rest, _) = wires::parts().named_in(&words)?;
    let about = entries().iter().find(|about| about.of == part.name)?;
    // "How does a servo motor work, and what is a stepper" names two.
    if wires::parts().named_in(&rest).is_some_and(|(other, ..)| other.name != part.name) {
        return None;
    }
    wanted(&rest).map(|wanted| (part, about, wanted))
}

/// How it works, and what kind it is: nothing else she knows says that.
pub(super) fn answer(question: &str) -> Option<Answer> {
    asked(question).filter(|(.., wanted)| matches!(wanted, Wanted::Works | Wanted::Kind)).map(|(part, about, wanted)| told(part, about, wanted))
}

/// What it needs, what it is for and what can stand in its place, where no note is sure.
pub(super) fn more(question: &str) -> Option<Answer> {
    asked(question).map(|(part, about, wanted)| told(part, about, wanted))
}

fn told(part: &'static Part, about: &'static About, wanted: Wanted) -> Answer {
    let others: Vec<&'static Part> = about.instead.split('|').filter_map(|name| wires::parts().find(name)).collect();
    let instead = others.iter().map(|other| other.name.as_str()).collect::<Vec<_>>().join(", ");
    let mut rows = vec![
        (Wanted::Kind, facts::Row::plain("Kind", &about.kind)),
        (Wanted::Supply, facts::Row::plain("Supply", &about.supply)),
        (Wanted::Current, facts::Row::plain("Current", &about.current)),
        (Wanted::Use, facts::Row::plain("Good for", &about.used)),
    ];
    if !instead.is_empty() {
        rows.push((Wanted::Instead, facts::Row::plain("Instead", instead)));
    }
    // What was asked for stands first.
    rows.sort_by_key(|(of, _)| *of != wanted);
    let mut related = vec![(wires::title_of(part), part.asked_for())];
    if wanted == Wanted::Works {
        related.extend(next::rows_of(&part.name, 2));
    } else {
        related.push((about.title.clone(), format!("how does {} {} work", part.article(), part.name)));
    }
    if wanted == Wanted::Instead {
        related = others.iter().map(|other| (wires::title_of(other), other.asked_for())).collect();
    }
    let answer = match wanted {
        Wanted::Works => Answer::new(&about.title, &about.works).said_as(voice_of(about)),
        Wanted::Instead if others.is_empty() => begun(format!("In the place of {}", article_and_name(about)), "no-other-part"),
        Wanted::Instead => begun(format!("In the place of {}", article_and_name(about)), "another-part"),
        _ => begun(format!("{}, in short", wires::name_of(part)), "part-facts"),
    };
    Answer { rows: rows.into_iter().map(|(_, row)| row).collect(), related, lesson: part.lesson.as_deref(), ..answer.in_the_manner(Manner::Wire) }
}

/// "A servo", "an LED": the title has it already.
fn article_and_name(about: &About) -> &str {
    about.title.strip_prefix("How ").and_then(|rest| rest.strip_suffix(" works")).unwrap_or(&about.of)
}

fn voice_of(about: &About) -> String {
    format!("ask/works-{}", plain(&about.of).join("-"))
}

/// Everything she says here, for the recorder: the name of each recording and its words.
pub(super) fn spoken() -> impl Iterator<Item = (String, String)> {
    entries().iter().map(|about| (voice_of(about), about.works.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_is_of_a_part_and_is_whole() {
        let mut seen = BTreeSet::new();
        for about in entries() {
            assert!(wires::parts().find(&about.of).is_some() && seen.insert(voice_of(about)), "{}", about.of);
            assert!((60..=340).contains(&about.works.len()) && about.works.ends_with('.') && !about.works.contains(['{', '}', ';', '(']), "{}: {}", about.of, about.works.len());
            let part = wires::parts().find(&about.of).unwrap();
            assert_eq!(about.title, format!("How {} {} works", part.article(), part.name));
            assert!(about.title.len() <= 44, "{}", about.title);
            for value in [&about.kind, &about.supply, &about.current, &about.used] {
                assert!((2..=70).contains(&value.len()), "{}: {value}", about.of);
            }
            for other in about.instead.split('|').filter(|other| !other.is_empty()) {
                assert!(other != about.of && wires::parts().find(other).is_some(), "{}: {other}", about.of);
            }
        }
        assert!(entries().len() > 100);
    }

    #[test]
    fn what_is_wanted_of_a_part_is_known() {
        for (question, part, wanted) in [
            ("how does a servo work", "servo", Wanted::Works),
            ("explain how an ultrasonic sensor works", "HC-SR04", Wanted::Works),
            ("what is the working principle of the dht11", "DHT22", Wanted::Works),
            ("is the dht11 digital or analog", "DHT22", Wanted::Kind),
            ("is a buzzer an input or output", "buzzer", Wanted::Kind),
            ("is an lcd an output device", "LCD 1602", Wanted::Kind),
            ("what voltage does the rc522 need", "RC522", Wanted::Supply),
            ("how much current does a buzzer use", "buzzer", Wanted::Current),
            ("what is a potentiometer used for", "potentiometer", Wanted::Use),
            ("what can i use instead of an l298n", "L298N", Wanted::Instead),
        ] {
            let found = asked(question).map(|(part, _, wanted)| (part.name.as_str(), wanted));
            assert_eq!(found, Some((part, wanted)), "{question}");
        }
        for question in [
            "how do i make my servo work",
            "why does my dht11 not work",
            "how do i use a servo",
            "which pin is the output of the pir sensor connected to",
            "how do i turn on an led",
            "how does wifi work",
            "how does the servo work with the ultrasonic sensor",
        ] {
            assert!(asked(question).is_none(), "{question}: {:?}", asked(question).map(|(_, _, wanted)| wanted));
        }
    }
}
