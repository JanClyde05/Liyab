//! Round 25: what is asked next about a thing.
//!
//! Whoever has just read how a servo is joined asks "how many can I connect", "it shakes", "does it need its own power". Such a
//! question names nothing, and the notes are written for questions that say what they are about: of 174 of them, put behind 36
//! first questions on 28 December 2026, fewer than half were answered. So the usual ones stand in `answers/next.toml` under
//! the thing they are about, and a question is compared only with those of its own thing, by what it means. Among a dozen the
//! nearest is nearly always the right one, where among a thousand notes it is often a stranger.
//!
//! The same table answers a question that names the thing itself: "how many servos can I connect" is "how many can I connect"
//! of a servo.

use super::*;
use crate::sense;
use serde::Deserialize;

/// How near a question has to come to one of the usual ones, after a word on the thing.
pub(super) const NEAR: f32 = 0.72;
/// How near one has to come that names the thing, where no note is sure. Then nobody has said that it is about nothing else.
const NEAR_ALONE: f32 = 0.8;
/// From here on it is the same question in nearly the same words, and goes before a note.
const THE_SAME: f32 = 0.93;
/// And here it is the same word for word, but for the name: no note is surer than that.
const WORD_FOR_WORD: f32 = 0.985;
/// A note that is surer than this keeps its question.
const SURE_NOTE: f32 = 0.9;
/// Round 26, for the rows with the name of their thing in them, searched by meaning. On 1,324 plain questions 14 of the 16 rows that
/// came as near as this were right where no note was sure, and such a one is said as a best guess.
pub(super) const SPELLED_GUESS: f32 = 0.84;
/// From here on it is said without that word.
pub(super) const SPELLED_SAID: f32 = 0.9;
/// And here 13 of 23 were right: enough to stand among the choices, and not to be said.
pub(super) const SPELLED_OFFER: f32 = 0.76;
/// Nearer than this it goes before a note that is not quite sure.
const SPELLED_THE_SAME: f32 = 0.955;

#[derive(Deserialize)]
struct File {
    thing: Vec<Thing>,
    next: Vec<Next>,
}

/// A thing that is no part of `answers/wires.toml`: a radio, a word of Rust.
#[derive(Deserialize)]
struct Thing {
    name: String,
    #[serde(default)]
    also: String,
    /// The notes that speak of it.
    #[serde(default)]
    said: Vec<String>,
}

/// One question that is asked next, and what is said to it: a note there is, or words of its own.
#[derive(Deserialize)]
pub(super) struct Next {
    of: String,
    ask: String,
    #[serde(default)]
    note: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    say: String,
    #[serde(default)]
    lines: String,
    #[serde(default)]
    see: Vec<String>,
}

struct Book {
    entries: Vec<Next>,
    /// Every way each question is asked, with the place of its entry.
    ways: Vec<(usize, String)>,
    /// The things that have some, and the places of theirs.
    things: Vec<(String, Vec<usize>)>,
    /// Each way to write the name of a thing, as words, the longest first.
    names: Vec<(Vec<String>, usize)>,
    /// The note that speaks of a thing, by its id.
    said: BTreeMap<String, usize>,
}

fn book() -> &'static Book {
    static READ: OnceLock<Book> = OnceLock::new();
    READ.get_or_init(|| {
        let File { thing, next } = toml::from_str(include_str!("../../answers/next.toml")).unwrap_or_else(|problem| panic!("answers/next.toml: {problem}"));
        let mut things: Vec<(String, Vec<usize>)> = Vec::new();
        for (at, one) in next.iter().enumerate() {
            for name in one.of.split('|') {
                match things.iter_mut().find(|(known, _)| known == name) {
                    Some((_, entries)) => entries.push(at),
                    None => things.push((name.to_string(), vec![at])),
                }
            }
        }
        let place = |name: &str| things.iter().position(|(known, _)| known == name);
        let mut names: Vec<(Vec<String>, usize)> = Vec::new();
        let mut said = BTreeMap::new();
        for card in &wires::parts().cards {
            let Some(at) = place(&card.name) else { continue };
            names.extend(card.names().map(|way| (wires::plain(way), at)));
            for id in &card.see {
                // A note that two parts lead to speaks of neither of them alone.
                said.entry(id.clone()).and_modify(|other| *other = if *other == at { at } else { usize::MAX }).or_insert(at);
            }
        }
        said.retain(|_, at| *at != usize::MAX);
        for one in &thing {
            let Some(at) = place(&one.name) else { continue };
            names.extend(std::iter::once(one.name.as_str()).chain(one.also.split('|')).map(|way| (wires::plain(way), at)));
            said.extend(one.said.iter().map(|id| (id.clone(), at)));
        }
        names.retain(|(words, _)| !words.is_empty());
        names.sort_by_key(|(words, _)| std::cmp::Reverse((words.len(), words.iter().map(String::len).sum::<usize>())));
        let ways = next.iter().enumerate().flat_map(|(at, one)| one.ask.split('|').map(move |way| (at, way.to_string()))).collect();
        Book { entries: next, ways, things, names, said }
    })
}

/// The things that are named in some words: which one, and where its name stands.
fn named_in(words: &[String]) -> Vec<(usize, usize, usize)> {
    let is_it = wires::is_it;
    let mut found: Vec<(usize, usize, usize)> = Vec::new();
    for (name, thing) in &book().names {
        for (from, window) in words.windows(name.len()).enumerate() {
            let is_free = found.iter().all(|(_, other, length)| from + name.len() <= *other || other + length <= from);
            if is_free && window.iter().zip(name).all(|(said, word)| is_it(said, word)) {
                found.push((*thing, from, name.len()));
            }
        }
    }
    found
}

/// The question with "it" in the place of the name: "how far does a PIR sensor see" is "how far does it see", and "how many
/// servos can I use" is "how many can I use".
fn with_it(words: &[String], from: usize, length: usize) -> String {
    const COUNTED: &[&str] = &["many", "two", "three", "four", "several", "more", "another", "other", "which", "2", "3", "4", "5", "10", "multiple", "both"];
    const BEFORE_A_NAME: &[&str] = &["the", "a", "an", "my", "this", "that", "our", "your"];
    let (mut before, after) = (&words[..from], &words[from + length..]);
    if before.last().is_some_and(|word| COUNTED.contains(&word.as_str())) {
        return [before, after].concat().join(" ");
    }
    while let Some((_, rest)) = before.split_last().filter(|(word, _)| BEFORE_A_NAME.contains(&word.as_str())) {
        before = rest;
    }
    [before, &["it".to_string()], after].concat().join(" ")
}

/// Whether some words are names of things and nothing more: "servo", "the DHT22 humidity sensor". Who types that wants the thing.
fn is_only_a_name(words: &[String]) -> bool {
    let named = named_in(words);
    let is_in_a_name = |at: usize| named.iter().any(|(_, from, length)| (*from..from + length).contains(&at));
    words.iter().enumerate().all(|(at, word)| is_in_a_name(at) || matches!(word.as_str(), "a" | "an" | "the" | "my" | "please" | "and"))
}

/// "The DHT11 temperature and humidity sensor" names it twice, and one "it" is enough.
fn named_once(words: &[String]) -> Vec<(usize, String)> {
    let named = named_in(words);
    let mut things: Vec<usize> = named.iter().map(|(thing, ..)| *thing).collect();
    things.sort_unstable();
    things.dedup();
    let first_of = |thing: usize| named.iter().filter(|(other, ..)| *other == thing).map(|(_, from, length)| (*from, *length)).min();
    let without_the_others = |thing: usize| {
        let (first, length) = first_of(thing)?;
        let is_again = |at: usize| named.iter().any(|(other, from, length)| *other == thing && *from != first && (*from..from + length).contains(&at));
        let kept: Vec<String> = words.iter().enumerate().filter(|(at, _)| !is_again(*at)).map(|(_, word)| word.clone()).collect();
        Some((thing, with_it(&kept, first, length)))
    };
    things.into_iter().filter_map(without_the_others).collect()
}

/// The usual question of these things that comes nearest, and how near it comes.
fn nearest(things: &[usize], question: &str) -> Option<(&'static Next, f32)> {
    if things.is_empty() {
        return None;
    }
    let (encoder, _) = sense_ready()?;
    let book = book();
    let kept = sense::next().filter(|kept| kept.len() == book.ways.len())?;
    let each = kept.nearness_of_each(&encoder.embed(question));
    let is_theirs = |at: &usize| things.iter().any(|thing| book.things[*thing].1.contains(at));
    // "Make it move" is a wish, and "it does not move" is a trouble, however near they come to each other.
    let is_a_wish = wants_a_deed(question) && !says_no(question);
    let is_calm = !tells_of_a_trouble(question);
    let says_without = wires::plain(question).iter().any(|word| wires::is_in(word, "without alone need needs no"));
    let (near, (at, _)) = each
        .into_iter()
        .zip(&book.ways)
        .filter(|(_, (at, way))| is_theirs(at) && !(is_a_wish && says_no(way)) && !(is_calm && denies(way)) && (says_without || !is_without(way)))
        .max_by(|one, other| one.0.total_cmp(&other.0).then(other.1 .0.cmp(&one.1 .0)))?;
    Some((&book.entries[*at], near))
}

/// Whether some words begin with what is to be done.
fn wants_a_deed(said: &str) -> bool {
    const DEEDS: &str = "make let turn switch move start stop open close show put set play blink rotate spin run drive light keep";
    wires::plain(said).first().is_some_and(|word| wires::is_in(word, DEEDS))
}

/// Whether they tell of a trouble in any words: "it stays dark", "why does it hum". Who writes "esp32 transistor switch" does not, and
/// wants no row on one that does not switch.
fn tells_of_a_trouble(said: &str) -> bool {
    const TROUBLE: &str = "why dead dark dim stay stays stuck quiet silent problem problems error errors trouble troubles issue issues broken fault faulty weak slow strange \
        weird jump jumps jumping jitter jitters shake shakes shaking hum hums humming hot hang hangs freeze freezes blinking flicker flickers fix repair help lost loses missing bad \
        fail burnt burned dirty loose hard without instead off no low high late empty blank random";
    says_no(said) || wires::plain(said).iter().any(|word| wires::is_in(word, TROUBLE))
}

/// Whether a row of the table is on something that does not happen: "it does not switch".
fn denies(said: &str) -> bool {
    const NOT: &str = "not dont doesnt wont cant isnt cannot never nothing fails failed";
    wires::plain(said).iter().any(|word| wires::is_in(word, NOT))
}

/// "How do I use it without a board" and "how do I use it with a board" lie side by side in the numbers of the encoder, and mean the
/// opposite.
fn is_without(way: &str) -> bool {
    wires::plain(way).iter().any(|word| word == "without")
}

/// Whether they say that something is not as it should be.
fn says_no(said: &str) -> bool {
    const NO: &str = "not dont doesnt wont cant isnt cannot no never nothing only wrong fails failed stops stopped";
    wires::plain(said).iter().any(|word| wires::is_in(word, NO))
}

/// What is said when the thing that was spoken of does not work, whatever words that is told in.
pub(super) fn trouble_of(about: &Answer) -> Option<&'static Next> {
    const DOES_NOT_WORK: &str = "it does not work";
    let book = book();
    let of_the_thing = |thing: usize| book.things[thing].1.iter().map(|at| &book.entries[*at]).find(|one| one.ask.split('|').any(|way| way == DOES_NOT_WORK));
    spoken_of(about).into_iter().find_map(of_the_thing)
}

/// What was spoken of, as things of the table: named in the question, in the title, or by the note that was said.
fn spoken_of(about: &Answer) -> Vec<usize> {
    let named = |text: &str| named_in(&wires::plain(text)).into_iter().map(|(thing, ..)| thing).collect::<Vec<_>>();
    let mut things = named(&about.asked);
    if things.is_empty() {
        things = named(&about.title);
    }
    if things.is_empty() {
        things.extend(goes_on::note_of(about).and_then(|note| book().said.get(&note.id)));
    }
    things.sort_unstable();
    things.dedup();
    things
}

/// The names of the things that were spoken of.
pub(super) fn names_of(about: &Answer) -> Vec<&'static str> {
    spoken_of(about).into_iter().map(|thing| book().things[thing].0.as_str()).collect()
}

/// The usual question that this one is, asked after something was said, and how near it comes.
pub(super) fn after(about: &Answer, question: &str) -> Option<(&'static Next, f32)> {
    let words = wires::plain(question);
    if is_only_a_name(&words) {
        return None;
    }
    let things = spoken_of(about);
    let named = named_in(&words);
    // "How many LEDs can I connect", after a word on servos, is asked of LEDs. "What is the difference to a stepper" stands in
    // the table with that name in it.
    let names_another = named.iter().any(|(thing, ..)| !things.contains(thing));
    let alone = nearest(&things, question).filter(|(_, near)| !names_another || *near >= THE_SAME);
    // "How many servos can I connect", asked after a word on servos.
    let with_its_name = named_once(&words)
        .into_iter()
        .filter(|(thing, _)| things.contains(thing))
        .filter_map(|(thing, asked)| nearest(&[thing], &asked))
        .max_by(|one, other| one.1.total_cmp(&other.1));
    match (alone, with_its_name) {
        (Some(one), Some(other)) => Some(if other.1 > one.1 { other } else { one }),
        (one, other) => one.or(other),
    }
}

/// The words without the board that stands beside them: "DHT11 not working with ESP32" asks what "DHT11 not working" does. "Without
/// Arduino" keeps it, for that is what is asked.
fn without_the_board(words: &[String]) -> Vec<String> {
    const BOARDS: &str = "esp esp32 esp8266 arduino raspberry pico rp2040 stm32 nodemcu";
    /// What belongs to a name of a board, and to nothing by itself.
    const BEHIND: &str = "pi pico uno nano mega leonardo ide board c3 s3 c6 s2 wroom w 2 supermini super mini devkit v1 module";
    const LEADS: &str = "with on to in using from by and the an a my";
    let mut kept: Vec<String> = Vec::new();
    let mut is_behind = false;
    for (at, word) in words.iter().enumerate() {
        // "ESP-NOW" and "ESP-IDF" are no boards.
        let is_a_name = word == "esp" && words.get(at + 1).is_some_and(|next| matches!(next.as_str(), "now" | "idf" | "hal" | "01"));
        let stays = is_a_name || kept.last().is_some_and(|last| matches!(last.as_str(), "without" | "no" | "or" | "vs" | "than"));
        if !stays && (wires::is_in(word, BOARDS) || (is_behind && wires::is_in(word, BEHIND))) {
            while kept.last().is_some_and(|last| wires::is_in(last, LEADS)) {
                kept.pop();
            }
            is_behind = true;
        } else {
            kept.push(word.clone());
            is_behind = false;
        }
    }
    if kept.len() < 2 { words.to_vec() } else { kept }
}

/// The usual question that this one is, when it names the thing itself.
fn named(question: &str) -> Option<(&'static Next, f32)> {
    let words = wires::plain(question);
    let bare = without_the_board(&words);
    let as_it_is = named_by(&words);
    if bare == words {
        return as_it_is;
    }
    // Round 26: the board beside it says where, and not what.
    [as_it_is, named_by(&bare)].into_iter().flatten().max_by(|one, other| one.1.total_cmp(&other.1))
}

fn named_by(words: &[String]) -> Option<(&'static Next, f32)> {
    if words.len() > 16 || is_only_a_name(words) {
        return None;
    }
    let words = words.to_vec();
    let once = named_once(&words);
    // "DHT11 vs DHT22" names the same card twice, and stands in the table with both names.
    let as_it_stands = once.iter().map(|(thing, _)| (*thing, words.join(" "))).filter(|_| named_in(&words).len() > once.len());
    as_it_stands
        .chain(once.iter().cloned())
        .filter_map(|(thing, asked)| nearest(&[thing], &asked))
        .max_by(|one, other| one.1.total_cmp(&other.1))
}

/// The entry with this title, for somebody who presses its row.
pub(super) fn by_title(said: &str) -> Option<Answer> {
    let said = said.trim().trim_end_matches('?');
    book().entries.iter().find(|one| !one.title.is_empty() && one.title.trim_end_matches('?').eq_ignore_ascii_case(said)).map(Next::reply)
}

/// The entry that is remembered by this name.
pub(super) fn by_id(id: &str) -> Option<Answer> {
    book().entries.iter().find(|one| !one.id.is_empty() && one.id == id).map(Next::reply)
}

/// What is asked next about a part, as rows below its card: those with a title of their own, the most usual first.
pub(super) fn rows_of(part: &str, most: usize) -> Vec<(String, String)> {
    let Some((_, entries)) = book().things.iter().find(|(name, _)| name == part) else {
        return Vec::new();
    };
    entries.iter().map(|at| &book().entries[*at]).filter(|one| !one.title.is_empty()).take(most).map(|one| (one.title.clone(), one.title.clone())).collect()
}

/// How people write a thing: its name in the table, and the two plainest of its other names.
fn names_in_use(thing: &str, others: &str) -> Vec<String> {
    let main = thing.to_lowercase();
    let mut more: Vec<&str> = others.split('|').filter(|way| !way.is_empty() && *way != main).collect();
    more.sort_by_key(|way| (way.chars().any(|letter| letter.is_ascii_digit()), way.split(' ').count(), way.len()));
    let more: Vec<String> = more.into_iter().take(2).map(str::to_string).collect();
    std::iter::once(main).chain(more).collect()
}

/// A row with the name of its thing in the place of "it": "the ldr is always 4095", "how do i get ppm gas sensor".
struct Spelled {
    entry: usize,
    /// The name that stands in it.
    name: String,
    text: String,
}

fn spelled_out() -> &'static [Spelled] {
    static MADE: OnceLock<Vec<Spelled>> = OnceLock::new();
    MADE.get_or_init(|| {
        let File { thing, .. } = toml::from_str(include_str!("../../answers/next.toml")).unwrap_or_else(|problem| panic!("answers/next.toml: {problem}"));
        let others = |name: &str| -> String {
            let of_a_part = wires::parts().find(name).map(|part| part.names().skip(1).collect::<Vec<_>>().join("|"));
            of_a_part.or_else(|| thing.iter().find(|one| one.name == name).map(|one| one.also.clone())).unwrap_or_default()
        };
        let mut made = Vec::new();
        let mut seen = BTreeSet::new();
        for (entry, one) in book().entries.iter().enumerate() {
            for name in one.of.split('|').flat_map(|thing| names_in_use(thing, &others(thing))) {
                for way in one.ask.split('|') {
                    let words: Vec<&str> = way.split(' ').collect();
                    let text = match words.iter().position(|word| *word == "it") {
                        Some(at) => [&words[..at], &["the", name.as_str()], &words[at + 1..]].concat().join(" "),
                        None => format!("{way} {name}"),
                    };
                    if seen.insert(text.clone()) {
                        made.push(Spelled { entry, name: name.clone(), text });
                    }
                }
            }
        }
        made
    })
}

/// Whether a row stands under this heading.
#[cfg(test)]
pub(super) fn has_a_row(heading: &str) -> bool {
    book().entries.iter().any(|one| one.heading() == heading)
}

/// Every row spelled out, with the place of its entry. `liyab-check spelled` works out their numbers.
pub(super) fn spelled_questions() -> Vec<(String, String)> {
    spelled_out().iter().map(|one| (one.entry.to_string(), one.text.clone())).collect()
}

/// The row that comes nearest to a question by what it means, and how near it comes. "How do I convert gas reading to ppm" names its
/// thing by another word, and "why is my LDR reading always 4095" says more of it, so that the name alone does not lead there.
pub(super) fn by_meaning(question: &str) -> Option<(&'static Next, f32)> {
    let all = wires::plain(question);
    let words = without_the_board(&all);
    if words.len() < 3 || words.len() > 18 || is_only_a_name(&words) {
        return None;
    }
    let (encoder, _) = sense_ready()?;
    let rows = spelled_out();
    let kept = sense::next_spelled().filter(|kept| kept.len() == rows.len())?;
    let named = named_in(&words);
    let said: Vec<&String> = named.iter().flat_map(|(_, from, length)| &words[*from..from + length]).collect();
    let is_of_a_named_one = |row: &Spelled| named.iter().any(|(thing, ..)| book().things[*thing].1.contains(&row.entry));
    // "The motor makes a noise" is asked of a motor, and not of a stepper motor, which has that word in its name as well.
    let is_a_namesake = |row: &Spelled| row.name.split(' ').any(|word| said.iter().any(|one| *one == word)) && !is_of_a_named_one(row);
    let is_a_wish = wants_a_deed(question) && !says_no(question);
    let is_calm = !tells_of_a_trouble(question);
    let says_without = all.iter().any(|word| wires::is_in(word, "without alone need needs no"));
    let asked = if words == all { question.to_string() } else { words.join(" ") };
    let (near, row) = kept
        .nearness_of_each(&encoder.embed(&asked))
        .into_iter()
        .zip(rows)
        .filter(|(near, row)| *near >= SPELLED_OFFER && !(is_a_wish && says_no(&row.text)) && !(is_calm && denies(&row.text)) && (says_without || !is_without(&row.text)) && !is_a_namesake(row))
        .max_by(|one, other| one.0.total_cmp(&other.0).then(other.1.entry.cmp(&one.1.entry)))?;
    Some((&book().entries[row.entry], near))
}

/// Whether a row that was found by its meaning goes before the best note. `helps` says how sure that is.
pub(super) fn goes_before(near: f32, helps: f32, is_made: bool) -> bool {
    !is_made && near >= SPELLED_THE_SAME && helps < 0.97
}

/// The answer to a question that names the thing. `helps` says how sure the best note is, `is_one` whether she would say that
/// note, and `is_made` whether a program was put together for it.
pub(super) fn answer(question: &str, helps: f32, is_one: bool, is_made: bool) -> Option<Answer> {
    let (one, near) = named(question)?;
    // Round 30: "show the temperature on the OLED" had come to a row that says how it is done, with the program for it left out. Where there
    // is one, only a row with lines of its own goes before it.
    let has_lines = !one.lines.is_empty() || one.note().is_some_and(|note| !note.more.is_empty());
    let is_the_same = near >= THE_SAME && helps < 0.97 && (!is_made || has_lines);
    let goes_first = near >= WORD_FOR_WORD && !is_made || is_the_same || near >= NEAR_ALONE && !is_made && !(is_one && helps >= SURE_NOTE);
    goes_first.then(|| one.reply())
}

impl Next {
    /// The note it goes to, when it has no words of its own.
    pub(super) fn note(&self) -> Option<&'static Note> {
        answers::find(&self.note)
    }

    /// What stands over its answer.
    pub(super) fn heading(&self) -> &str {
        self.note().map_or(self.title.as_str(), |note| note.title.as_str())
    }

    /// The things it is asked of, its title and every way it is asked.
    pub(super) fn in_words(&self) -> String {
        format!("{} {} {}", self.of, self.heading(), self.ask)
    }

    /// The name it is remembered by, so that she does not say it twice.
    pub(super) fn name(&self) -> &str {
        if self.id.is_empty() { &self.note } else { &self.id }
    }

    fn manner(&self) -> Manner {
        let has = |list: &[&str]| self.of.split('|').any(|name| list.contains(&name));
        let title = self.title.to_lowercase();
        if [" that ", "only the first", "wrong", "no upload"].iter().any(|word| title.contains(word)) {
            Manner::Fix
        } else if title.contains("220 volts") {
            Manner::Warn
        } else if !self.lines.is_empty() {
            Manner::Code
        } else if has(&["Wi-Fi", "web server", "ESP-NOW", "MQTT", "Bluetooth", "LoRa module"]) {
            Manner::Radio
        } else if wires::parts().find(self.of.split('|').next().unwrap_or_default()).is_some() {
            Manner::Wire
        } else {
            Manner::Idea
        }
    }

    /// The lesson that goes on from it: that of its part, or of the first note it sends to.
    fn lesson(&self) -> Option<&'static str> {
        let of_the_part = wires::parts().find(self.of.split('|').next()?).and_then(|part| part.lesson.as_deref());
        of_the_part.or_else(|| self.see.iter().filter_map(|id| answers::find(id)).find_map(|note| note.lesson.as_deref()))
    }

    pub(super) fn reply(&'static self) -> Answer {
        if let Some(note) = self.note() {
            return note_answer(note);
        }
        let mut answer = Answer::new(&self.title, &self.say).said_as(format!("ask/next-{}", self.id)).in_the_manner(self.manner());
        answer.more = self.lines.trim_matches('\n').to_string();
        // What the lines do to a strip can be seen as well.
        const SHOWS: [(&str, &str); 3] = [("strip-rainbow", "rainbow"), ("strip-effects", "running light"), ("strip-bright", "how bright")];
        answer.on_a_strip = SHOWS.iter().find(|(id, _)| *id == self.id).and_then(|(_, effect)| wishes::strips::show_of(effect));
        answer.put = !answer.more.is_empty();
        answer.lesson = self.lesson();
        answer.related = self.see.iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())).collect();
        answer.told.push(self.id.as_str());
        answer
    }
}

/// Every way each question is asked, with the place of its entry: what `liyab-check usual` works the numbers out for.
pub(super) fn usual_questions() -> Vec<(String, String)> {
    book().ways.iter().map(|(at, way)| (at.to_string(), way.clone())).collect()
}

/// What she says here, for the recorder.
pub(super) fn spoken() -> impl Iterator<Item = (String, String)> {
    book().entries.iter().filter(|one| !one.id.is_empty()).map(|one| (format!("ask/next-{}", one.id), one.say.clone()))
}

/// The lines of those that have some, with their names.
pub(super) fn programs() -> impl Iterator<Item = (&'static str, &'static str)> {
    book().entries.iter().filter(|one| !one.lines.is_empty()).map(|one| (one.id.as_str(), one.lines.trim_matches('\n')))
}

/// For the study: the usual question that comes nearest, by its name, and how near it comes.
pub(super) fn guess(question: &str, about: Option<&Answer>) -> Option<(&'static str, f32)> {
    let found = match about {
        Some(about) => after(about, question),
        None => named(question),
    };
    found.map(|(one, near)| (one.name(), near))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_that_are_spelled_out_are_those_of_the_table() {
        let texts = spelled_questions();
        assert!(texts.len() > 10_000 && texts.iter().any(|(_, text)| text == "how many can i connect servo"), "{}", texts.len());
        if sense::encoder().is_some() {
            let kept = sense::next_spelled().expect("answers/next-spelled.bin reads: run liyab-check spelled");
            assert_eq!(kept.texts, sense::texts_sha256(&texts), "run liyab-check spelled crates/liyab-core/answers/next-spelled.bin");
        }
    }

    #[test]
    fn the_board_beside_a_question_is_left_out() {
        for (asked, wanted) in [
            ("dht11 not working with esp32", "dht11 not working"),
            ("esp32 servo motor not working", "servo motor not working"),
            ("how to connect ir led to esp32 board", "how to connect ir led"),
            ("hc-05 not connecting on arduino uno", "hc 05 not connecting"),
            ("raspberry pi pico w servo jitters", "servo jitters"),
            ("can i use a servo without arduino", "can i use a servo without arduino"),
            ("does it need a board", "does it need a board"),
            ("esp32 servo", "esp32 servo"),
            ("how do i use esp now with 3 boards", "how do i use esp now with 3 boards"),
        ] {
            assert_eq!(without_the_board(&wires::plain(asked)).join(" "), wanted, "{asked}");
        }
    }

    #[test]
    fn with_a_board_is_not_without_one() {
        if sense::encoder().is_none() {
            return;
        }
        let row_of = |question: &str| [named(question), by_meaning(question)].into_iter().flatten().filter(|(_, near)| *near >= THE_SAME).map(|(one, _)| one.id.as_str()).collect::<Vec<_>>();
        assert!(!row_of("how do i use rfid-rc522 with an arduino").contains(&"part-needs-board"));
        assert!(row_of("how do i use the rc522 without an arduino").contains(&"part-needs-board"));
        assert!(!row_of("esp32 transistor switch").contains(&"transistor-dead"));
    }

    #[test]
    fn a_row_is_found_by_what_it_means() {
        if sense::encoder().is_none() {
            return;
        }
        for (question, wanted) in [
            ("why is my ldr reading always 4095", "analog-still"),
            ("how do i convert gas reading to ppm", "gas-ppm"),
            ("can the relay turn on an electric fan", "relay-mains"),
            ("how do i control 8 relays", "relay-many"),
        ] {
            let found = by_meaning(question).map(|(row, near)| (row.name(), near >= SPELLED_GUESS));
            assert_eq!(found, Some((wanted, true)), "{question}");
        }
        // A stepper has the word motor in its name, and is not meant.
        let motor = by_meaning("the motor makes a noise but does not move").map(|(row, _)| row.name());
        assert_ne!(motor, Some("stepper-hums"));
        for question in ["what is a variable", "servo", "how do i save my sketch"] {
            assert!(by_meaning(question).is_none_or(|(_, near)| near < SPELLED_GUESS), "{question}: {:?}", by_meaning(question).map(|(row, near)| (row.name(), near)));
        }
    }

    #[test]
    fn every_entry_says_something_and_leads_somewhere() {
        let book = book();
        let mut recordings = BTreeSet::new();
        let mut ways = BTreeSet::new();
        for one in &book.entries {
            let name = one.name();
            for thing in one.of.split('|') {
                let is_known = wires::parts().cards.iter().any(|card| card.name == thing) || book.names.iter().any(|(words, _)| *words == wires::plain(thing));
                assert!(is_known, "{name}: {thing}");
                for way in one.ask.split('|') {
                    assert!(way.len() >= 7 && way == way.trim() && way == way.to_lowercase(), "{name}: {way}");
                    assert!(ways.insert((thing, way)), "{thing}: '{way}' stands twice");
                }
            }
            assert!(one.ask.split('|').count() >= 2, "{name}");
            if one.id.is_empty() {
                assert!(one.note().is_some() && one.say.is_empty() && one.title.is_empty(), "{name}");
                continue;
            }
            assert!(one.note.is_empty() && recordings.insert(one.id.as_str()) && answers::find(&one.id).is_none(), "{name}");
            assert!((1..=44).contains(&one.title.chars().count()), "{name}: {}", one.title);
            assert!((60..340).contains(&one.say.len()) && one.say.ends_with('.') && !one.say.contains([';', '\u{2014}', '(', '{', '\n']), "{name}: {}", one.say.len());
            assert!(!one.see.is_empty() && one.see.iter().all(|id| answers::find(id).is_some()), "{name}: {:?}", one.see);
        }
        for (words, thing) in &book.names {
            let twice = book.names.iter().find(|(other, at)| other == words && at != thing);
            assert!(twice.is_none(), "{words:?} names two things");
        }
    }

    #[test]
    fn a_name_alone_is_no_question() {
        for said in ["servo", "the DHT22 humidity sensor", "my relay please"] {
            assert!(is_only_a_name(&wires::plain(said)), "{said}");
        }
        assert!(!is_only_a_name(&wires::plain("servo or stepper")) && !is_only_a_name(&wires::plain("servo shakes")));
    }

    #[test]
    fn the_name_gives_way_to_it() {
        let put = |question: &str| named_once(&wires::plain(question))[0].1.clone();
        assert_eq!(put("How far does a PIR sensor see?"), "how far does it see");
        assert_eq!(put("how many servos can i connect"), "how many can i connect");
        assert_eq!(put("why does my hc-sr04 show 0"), "why does it show 0");
        assert_eq!(put("why does the HC-SR04 ultrasonic sensor show 0"), "why does it show 0");
    }

    #[test]
    fn the_numbers_are_those_of_the_table() {
        let Some((encoder, _)) = sense_ready() else { return };
        let kept = sense::next().expect("answers/next.bin reads: run liyab-check usual");
        assert_eq!(kept.texts, sense::texts_sha256(&usual_questions()), "run liyab-check usual crates/liyab-core/answers/next.bin");
        assert_eq!(kept.model, encoder.weights_sha256);
        for (question, name) in [
            ("how many servos can i connect to one board", "how-two-servos"),
            ("how far can a pir sensor see", "motion-range"),
            ("can i cut a neopixel strip", "strip-cut"),
            ("how do i print a struct", "struct-print"),
            ("dht11 or dht22", "dht-which"),
        ] {
            let (found, near) = guess(question, None).expect("it names a thing");
            assert!(found == name && near >= NEAR_ALONE, "{question}: {found} {near}");
        }
    }
}
