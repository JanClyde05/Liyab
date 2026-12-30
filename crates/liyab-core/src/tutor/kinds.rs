//! The kinds of a thing: "types of capacitors", "what kinds of relays are there", "which type of battery should I use".
//!
//! Round 28, 30 December 2026. A student of electronics asks this before every exam, 59 of 12,821 questions out of search boxes do
//! as well, and of thirty that were tried she answered six. The notes tell how a thing is used, and none of them can stand for all
//! that a word covers. So each thing has a small table in `answers/kinds.toml`: its kinds, what each is like, and when to take it.
//!
//! "What type of sensor is a PIR" asks what a thing belongs to, and that is told elsewhere.

use super::wires::{is_in, is_it, plain};
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    group: Vec<Group>,
}

#[derive(Deserialize)]
struct Group {
    names: String,
    #[serde(default)]
    title: String,
    /// "Ceramic | Small and flat ...": the name of a kind, and what there is to say of it.
    kinds: Vec<String>,
    /// Its name alone asks for them: "lipo battery connector".
    #[serde(default)]
    alone: bool,
    #[serde(default)]
    also: String,
    #[serde(default)]
    see: Vec<String>,
}

impl Group {
    fn title(&self) -> String {
        if !self.title.is_empty() {
            return self.title.clone();
        }
        let name = self.names.split('|').next().unwrap_or(&self.names);
        let many = match name {
            name if name.ends_with(['s', 'x']) || name.ends_with("ch") => format!("{name}es"),
            name if name.ends_with('y') && !name.ends_with("ay") && !name.ends_with("ey") => format!("{}ies", &name[..name.len() - 1]),
            name => format!("{name}s"),
        };
        format!("The kinds of {many}")
    }

    fn rows(&self) -> Vec<facts::Row> {
        self.kinds.iter().filter_map(|kind| kind.split_once(" | ")).map(|(name, what)| facts::Row::plain(name, what)).collect()
    }
}

fn groups() -> &'static [Group] {
    static READ: OnceLock<Vec<Group>> = OnceLock::new();
    READ.get_or_init(|| {
        let File { group } = toml::from_str(include_str!("../../answers/kinds.toml")).unwrap_or_else(|problem| panic!("answers/kinds.toml: {problem}"));
        group
    })
}

/// Every name as its words, the longest first: "rotary encoder" before "encoder", "temperature sensor" before "sensor".
fn names() -> &'static [(Vec<String>, usize)] {
    static READ: OnceLock<Vec<(Vec<String>, usize)>> = OnceLock::new();
    READ.get_or_init(|| {
        let mut names: Vec<_> = groups().iter().enumerate().flat_map(|(at, group)| group.names.split('|').map(move |name| (plain(name), at))).collect();
        names.sort_by_key(|(words, _)| std::cmp::Reverse(words.len()));
        names
    })
}

/// Words that ask for all of them, and those that ask for one.
const ALL: &str = "types kinds sorts classification classifications varieties variety categories";
const ONE: &str = "type kind sort";
/// Words that may stand around such a question and change nothing in it.
const AROUND: &str = "the a an of are there is what whats which how many much different various several all any some every list name me about explain explained describe describing give show tell \
    in on for with and or their its to do does i we you can could would should use used using uses need needed choose take pick best main common basic important popular available exist existing \
    commonly mostly usually generally electronics electronic electrical electricity world beginners beginner student students example examples symbol symbols picture pictures \
    image images pdf chart table names function functions working principle application applications arduino esp32 raspberry pi pico stm32 board boards project projects iot robot robotics \
    embedded systems system diy small module modules please market today practice real life daily brief short notes detail details";
/// What a kind is taken for stands behind these, and need not be known: "types of sensors used in agriculture".
const PURPOSE: &str = "in for used with by";

/// "How many RFID frequencies are there" asks for all of them as well, and a few things are asked for by their name: "lipo battery
/// connector".
fn counted_or_named(words: &[String]) -> Option<&'static Group> {
    let is_named = |some: &[String], name: &[String]| some.len() == name.len() && some.iter().zip(name).all(|(said, word)| is_it(said, word));
    if let [how, many, middle @ .., are, there] = words {
        if how == "how" && many == "many" && is_in(are, "are is") && there == "there" {
            return names().iter().find(|(name, _)| is_named(middle, name)).map(|(_, group)| &groups()[*group]);
        }
    }
    const WITH_IT: &str = "name names size sizes adapter adapters strip clip clips holder types type kinds";
    let (name, group) = names().iter().find(|(name, group)| groups()[*group].alone && words.windows(name.len()).any(|some| is_named(some, name)))?;
    // "Solar panel connectors mc4" has two of its names.
    let is_its_name = |word: &String| names().iter().any(|(other, place)| place == group && matches!(other.as_slice(), [only] if only == word));
    let of_it = |word: &String| name.iter().any(|part| is_it(word, part)) || is_in(word, WITH_IT) || is_in(word, AROUND) || is_its_name(word);
    words.iter().all(of_it).then(|| &groups()[*group])
}

/// The group that a question asks for, when it asks for nothing else.
fn asked(question: &str) -> Option<&'static Group> {
    let words = plain(question);
    if words.len() > 16 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    if let Some(group) = counted_or_named(&words) {
        return Some(group);
    }
    let at = words.iter().position(|word| is_in(word, ALL) || is_in(word, ONE))?;
    let is_one = is_in(&words[at], ONE);
    // "What type of sensor" asks for one of them, and "type a letter" is an order.
    if is_one && !words[..at].iter().any(|word| is_in(word, "what which whats best")) {
        return None;
    }
    let begins = |from: usize| {
        names().iter().find(|(name, _)| words[from..].len() >= name.len() && words[from..].iter().zip(name).all(|(said, word)| is_it(said, word))).map(|(name, group)| (from + name.len(), *group))
    };
    // "Types of the different basic capacitors": the name stands behind the words that say nothing.
    let behind = words.get(at + 1).filter(|word| is_in(word, "of for in")).and_then(|_| {
        let from = (at + 2..words.len()).find(|from| begins(*from).is_some() || !is_in(&words[*from], AROUND))?;
        begins(from).map(|(end, group)| (at, end, group))
    });
    // "Capacitor types", "how many relay types are there": it stands right before them.
    let before = || {
        let ends = |name: &[String]| words[..at].len() >= name.len() && words[at - name.len()..at].iter().zip(name).all(|(said, word)| is_it(said, word));
        names().iter().find(|(name, _)| ends(name)).map(|(name, group)| (at - name.len(), at + 1, *group))
    };
    let (from, to, group) = behind.or_else(before)?;
    let is_known = |word: &String| is_in(word, AROUND);
    let tail = &words[to..];
    // "What type of battery is a CR2032" asks what that one is.
    if is_one && tail.first().is_some_and(|next| is_in(next, "is are does")) && !tail.iter().any(|word| is_in(word, "best used needed good better")) {
        return None;
    }
    // Two or three words say what for: "used in agriculture", "for home automation".
    let purpose = tail.iter().position(|word| is_in(word, PURPOSE)).unwrap_or(tail.len());
    let strange = |some: &[String]| some.iter().filter(|word| !is_known(word)).count();
    // Who asks for one of them for a certain thing gets the note on that, where there is one.
    let most = if is_one { 1 } else { 3 };
    (words[..from].iter().all(is_known) && strange(&tail[..purpose]) == 0 && strange(&tail[purpose..]) <= most).then(|| &groups()[group])
}

/// The table of the kinds, where no note was written for this very question.
pub(super) fn answer(question: &str) -> Option<Answer> {
    let group = asked(question).filter(|_| !syntax::belongs_to_another(question, "", &[]))?;
    Some(Answer {
        rows: group.rows(),
        also: group.also.clone(),
        related: group.see.iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())).collect(),
        ..begun(group.title(), "the-kinds").in_the_manner(Manner::Idea)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kinds_of_a_thing_stand_side_by_side() {
        for (question, title, kind) in [
            ("types of capacitors", "The kinds of capacitors", "Electrolytic"),
            ("what are the different types of diodes", "The kinds of diodes", "Schottky, 1N5819"),
            ("how many types of relay module", "The kinds of relays", "Latching"),
            ("how many types of relays are there", "The kinds of relays", "Reed"),
            ("capacitor types", "The kinds of capacitors", "Film"),
            ("types of lipo battery", "The kinds of LiPo batteries", "2S"),
            ("how many types of 18650 batteries are there", "The kinds of 18650 cells", "Protected"),
            ("what kind of battery should i use for my project", "The kinds of batteries", "Alkaline"),
            ("types of sensors used in agriculture", "The kinds of sensors", "Water"),
            ("types of temperature sensors", "The kinds of temperature sensors", "Thermistor"),
            ("vibration motor", "", ""),
            ("types of communication protocols in embedded systems", "The ways boards and parts talk", "SPI"),
            ("classification of transistors", "The kinds of transistors", "NPN, 2N2222"),
            ("types of logic gates with symbols", "The kinds of logic gates", "NAND, 7400"),
            ("explain the types of filters in electronics", "The kinds of filters", "Notch"),
            ("types of switches", "The kinds of switches", "Rocker"),
            ("which type of motor driver is best for a robot car", "The kinds of motor drivers", "DRV8833, TB6612"),
            ("how many rfid frequencies are there", "The frequencies of RFID", "13.56 MHz"),
            ("how many sensors are there", "The kinds of sensors", "Water"),
            ("lipo battery connector", "The kinds of battery connectors", "XT60"),
            ("lipo battery connector types chart", "The kinds of battery connectors", "JST XH, 2.5 mm"),
            ("solar panel connectors mc4", "The kinds of solar connectors", "MC4"),
            ("types of force sensors", "The kinds of force sensors", "FSR, a thin disk"),
        ] {
            let told = answer(question);
            assert_eq!(told.as_ref().map(|told| told.title.as_str()).unwrap_or_default(), title, "{question}");
            assert!(title.is_empty() || told.unwrap().rows.iter().any(|row| row.name == kind), "{question}: no {kind}");
        }
        for question in [
            "what type of sensor is a pir",
            "what type of battery is a cr2032",
            "types of errors in rust",
            "type of a variable",
            "how do i type a letter",
            "which type is u8",
            "types of caves in rust",
            "how do i wire a relay",
            "what kind of person uses a capacitor",
            "types of motors",
            "how many leds are on",
            "how do i solder a battery connector",
        ] {
            assert!(answer(question).is_none(), "{question}: {:?}", answer(question).map(|told| told.title));
        }
    }

    #[test]
    fn every_group_is_whole() {
        let mut seen = BTreeSet::new();
        for group in groups() {
            for name in group.names.split('|') {
                assert!(seen.insert(plain(name)), "{name} stands in two groups");
            }
            assert!((2..=10).contains(&group.kinds.len()) && group.rows().len() == group.kinds.len(), "{}", group.names);
            for row in group.rows() {
                assert!((1..=40).contains(&row.name.len()), "{}: {}", group.names, row.name);
                assert!((8..=140).contains(&row.value.len()) && row.value.ends_with('.'), "{}: {}", group.names, row.value);
                assert!(!row.value.contains([';', '\u{2014}', '\u{2013}']), "{}: {}", group.names, row.value);
            }
            for note in &group.see {
                assert!(answers::find(note).is_some(), "{}: {note}", group.names);
            }
            assert!(group.also.is_empty() || group.also.ends_with('.'), "{}", group.names);
        }
        assert!(groups().len() >= 80);
    }
}
