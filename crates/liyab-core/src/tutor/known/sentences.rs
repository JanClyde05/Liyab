//! A whole sentence, and what of all that is stored answers it.
//!
//! Round 29, 31 December 2026. "We are creating a graphical interface for our class project, so could you show me some sample Arduino
//! code for using a TFT display?" The notebook has that very question, "arduino tft display code", and she said that she has no note on
//! it. The numbers of the encoder found the right entry first 70 times of a hundred, and the judge of short questions threw it away: it had
//! learned from questions of a few words, and a sentence has a dozen words that no stored question has.
//!
//! So 13,982 stored questions were wrapped into a sentence each by the teacher, and a step (`answers/sentence-step.bin`) was learned from
//! them that moves the numbers of a sentence towards those of the short question in it.
//!
//! That found the entries, and did nothing for the sentences of a class, which are about her own notes as often. Then 4,800 of those were
//! graded, each with the six stored answers that lie nearest, with her own first three notes and with what she showed. What she showed
//! answered 42 of a hundred. Something that is stored answered 89. So what is known was there, and the choice was weak. Now every one of
//! these candidates is read by the judge network, notes and entries alike, and one small net (`training/sentences.json`), taught on the
//! grades, says how probable it is that each of them answers. The one that stands first is said. On projects it had not seen that came to
//! 56 of a hundred, where the teacher, asked twice, agrees with itself at 60. The scripts are in `docs/research/round29/`.

use super::*;

/// So many of the nearest stored questions are looked at, and so many entries and notes among them are weighed.
const LOOKED_AT: usize = 60;
const NEAREST: usize = 6;

/// So many of her own first notes are weighed with them, as long as anything speaks for them.
const HER_FIRST: usize = 3;
const SPOKEN_FOR: f32 = 0.04;

/// What an answer is worth that holds in C or with a library of Arduino, where nobody asked for those: the teacher did not know that the
/// program it is shown in is one for Rust.
const OF_ANOTHER_WORLD: f32 = 0.75;

/// And a note whose lines can be put into the sketch, where somebody asks how a thing is done: neither the judge nor the teacher saw
/// those lines. So much of what is missing to certainty is added.
const WITH_ITS_LINES: f32 = 0.3;

/// A note has her voice, a lesson and rows that lead on, and a line of the bank has not. So a note that may be shown at all goes before a line
/// that is hardly more probable. On held-out questions this changes nothing for better or worse.
const A_NOTE_HAS_MORE: f32 = 0.05;

/// Whether somebody asks how a thing is done, or for its code: "how to blink an led using esp32", "rust code for motors".
fn asks_how(question: &str) -> bool {
    let words = flat_words(question);
    let does = |word: &str| matches!(word, "to" | "do" | "can" | "would" | "should" | "could");
    frames_of(question)[CODE] || words.windows(2).any(|two| two[0] == "how" && does(&two[1]))
}

/// What stands behind the signs of the judge for short questions: how near the two lie without the step, whether it is a note, how long the
/// stored question is, the word of the judge network, and how far that is ahead of its word on the best of the others.
const MORE_SIGNS: usize = 5;

/// The net that was taught on the grades of the sentences, and where it speaks.
#[derive(Deserialize)]
struct Judge {
    #[serde(flatten)]
    net: decide::Net,
    /// From here on it is said, from here on shown as a guess, and from here on a row under another answer.
    said: f32,
    shown: f32,
    offered: f32,
}

fn judge() -> &'static Judge {
    static READ: OnceLock<Judge> = OnceLock::new();
    READ.get_or_init(|| serde_json::from_str(include_str!("../../../training/sentences.json")).expect("training/sentences.json"))
}

/// Whose a stored question is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Whose {
    Entry(usize),
    /// A note, or a way to ask that belongs to the coach or to the window, by its name among the owners of the declared questions.
    Declared(&'static str),
}

/// What may be said to a sentence, by the question of it that lies nearest.
struct Candidate {
    whose: Whose,
    /// The place of that question: first come the forms of the bank, then the ways the notes are asked for.
    place: usize,
    near: f32,
    /// How near the second one lies.
    second: Option<f32>,
}

/// What a sentence may ask for, and how probable it is that this answers it.
#[derive(Clone, Copy, Debug)]
struct Meant {
    whose: Whose,
    chance: f32,
    /// Whether the older voice says the same: her own net with its graded questions for a note, the judge of short questions for a line of
    /// the bank.
    agrees: bool,
}

impl Meant {
    /// Said for sure is only what two voices agree on. On 628 questions out of forums this net alone was sure of 135 answers, and four of
    /// ten were right. Where the older voice said the same it was nine of ten, on 88. The rest is shown as what it is, her best guess.
    fn is_sure(&self) -> bool {
        self.chance >= judge().said && self.agrees
    }
}

/// Every way a note is asked for, in the order of `answers/declared.bin`.
fn ways() -> &'static [(String, String)] {
    static MADE: OnceLock<Vec<(String, String)>> = OnceLock::new();
    MADE.get_or_init(declared_texts)
}

/// The entry of the bank that a form belongs to.
fn entry_of(form: usize) -> usize {
    book().entries.partition_point(|entry| entry.forms.end <= form)
}

/// What lies nearest to a sentence, her own first notes, and what she would say now.
fn candidates(weighed: &[decide::Weighed], own: Option<Whose>, near: &[f32], first_way: usize) -> Vec<Candidate> {
    let by_nearness = |one: &usize, other: &usize| near[*other].total_cmp(&near[*one]);
    let whose = |place: usize| if place < first_way { Whose::Entry(entry_of(place)) } else { Whose::Declared(ways()[place - first_way].0.as_str()) };
    let mut nearest: Vec<usize> = (0..near.len()).collect();
    if nearest.len() > LOOKED_AT {
        nearest.select_nth_unstable_by(LOOKED_AT, by_nearness);
        nearest.truncate(LOOKED_AT);
    }
    nearest.sort_by(by_nearness);
    let mut found: Vec<Candidate> = Vec::new();
    for place in nearest {
        let whose = whose(place);
        match found.iter_mut().find(|one| one.whose == whose) {
            Some(one) => one.second = one.second.or(Some(near[place])),
            None => found.push(Candidate { whose, place, near: near[place], second: None }),
        }
    }
    found.truncate(NEAREST);
    let her_first = weighed.iter().take(HER_FIRST).filter(|one| one.helps >= SPOKEN_FOR).map(|one| Whose::Declared(one.note.id.as_str()));
    for whose in her_first.chain(own) {
        if found.iter().any(|one| one.whose == whose) {
            continue;
        }
        let mut places: Vec<usize> = match whose {
            Whose::Entry(entry) => book().entries[entry].forms.clone().collect(),
            Whose::Declared(id) => ways().iter().enumerate().filter(|(_, (of, _))| of == id).map(|(way, _)| first_way + way).collect(),
        };
        places.sort_by(by_nearness);
        if let Some(&place) = places.first() {
            found.push(Candidate { whose, place, near: near[place], second: places.get(1).map(|place| near[*place]) });
        }
    }
    found
}

/// What may be said to a question, the most probable first. `own` is what she would say now, if it is a note or an entry. The numbers of a
/// whole sentence take the step to the short question in it, and those of a short question are what they are.
fn read(asked: &decide::Asked, own: Option<Whose>, is_whole: bool) -> Vec<Meant> {
    let (Some(raw), Some(step), Some(bank), Some(declared)) = (asked.vector(), sense::sentence_step(), numbers(), sense::declared()) else { return Vec::new() };
    if ways().len() != declared.len() {
        return Vec::new();
    }
    let vector = if is_whole { step.taken(raw) } else { raw.to_vec() };
    let mut near = bank.nearness(&vector);
    let first_way = near.len();
    near.extend(declared.nearness_of_each(&vector));
    let weighed = decide::weighed(asked);
    let by_words = super::found(asked);
    let agrees = |whose: Whose| match whose {
        Whose::Declared(id) => weighed.iter().any(|one| one.note.id == id && decide::is_sure(one.helps)),
        Whose::Entry(entry) => by_words.iter().any(|one| one.entry == entry && one.is_said()),
    };
    let found = candidates(&weighed, own, &near, first_way);
    let said: Vec<(usize, (String, String))> = found.iter().enumerate().filter_map(|(at, one)| Some((at, one.whose.as_read()?))).collect();
    let texts: Vec<(String, String)> = said.iter().map(|(_, text)| text.clone()).collect();
    let Some(words) = decide::judged(asked.read_as(), &texts) else { return Vec::new() };
    let ahead = decide::ahead(&words);
    let hers = picker().hers(raw);
    let wants_lines = asks_how(asked.read_as());
    let mut out: Vec<Meant> = said
        .iter()
        .zip(words.iter().zip(&ahead))
        .map(|((at, _), (word, ahead))| {
            let one = &found[*at];
            let is_a_note = one.place >= first_way;
            let stored = if is_a_note { ways()[one.place - first_way].1.as_str() } else { book().forms[one.place] };
            let raw_near = if is_a_note { sense::dot(raw, declared.vector(one.place - first_way)) } else { bank.near_of(one.place, raw) };
            let mut others: Vec<f32> = found.iter().enumerate().filter(|(other, _)| other != at).map(|(_, one)| one.near).collect();
            others.sort_by(|one, other| other.total_cmp(one));
            let others = [others.first().copied().unwrap_or(0.5), others.get(1).copied().unwrap_or(0.5)];
            let signs = signs_of(asked.read_as(), stored, one.near, others, one.second.unwrap_or(one.near - 0.1), hers, [raw_near, f32::from(u8::from(is_a_note)), *word, *ahead]);
            let is_foreign = matches!(one.whose, Whose::Entry(entry) if in_rust::is_of_another_world(&book().entries[entry], asked.read_as()));
            let has_lines = wants_lines && matches!(one.whose, Whose::Declared(id) if answers::find(id).is_some_and(|note| note.put));
            let chance = judge().net.chance(&signs) * if is_foreign { OF_ANOTHER_WORLD } else { 1.0 };
            Meant { whose: one.whose, chance: if has_lines { chance + (1.0 - chance) * WITH_ITS_LINES } else { chance }, agrees: agrees(one.whose) }
        })
        .collect();
    let has_more = |one: &Meant| matches!(one.whose, Whose::Declared(_)) && one.chance >= judge().shown;
    let worth = |one: &Meant| one.chance + if has_more(one) { A_NOTE_HAS_MORE } else { 0.0 };
    out.sort_by(|one, other| worth(other).total_cmp(&worth(one)));
    out
}

/// The signs of the judge for short questions, and five more: `more` holds how near the two lie without the step, whether it is a note, the
/// word of the judge network, and how far it is ahead.
fn signs_of(sentence: &str, stored: &str, near: f32, others: [f32; 2], second: f32, hers: f32, more: [f32; 4]) -> [f32; SIGNS.len() + MORE_SIGNS] {
    let mut out = [0.0; SIGNS.len() + MORE_SIGNS];
    out[..SIGNS.len()].copy_from_slice(&signs(sentence, stored, near, others, second, hers));
    let long = (1.0 + stored.split_whitespace().count() as f32).ln();
    out[SIGNS.len()..].copy_from_slice(&[more[0], more[1], long, more[2], more[3]]);
    out
}

impl Whose {
    /// The name under which the judge's word on it is kept, and what the judge reads of it. None for a way to ask that belongs to the coach
    /// or to the window.
    fn as_read(self) -> Option<(String, String)> {
        match self {
            Whose::Entry(at) => {
                let entry = &book().entries[at];
                Some((format!("known/{at}"), format!("{}. {}", entry.title, entry.says)))
            }
            Whose::Declared(id) => answers::find(id).map(|note| (note.id.clone(), note.checked_text())),
        }
    }

    fn reply(self, question: &str, board: &Board) -> Option<Answer> {
        match self {
            Whose::Entry(entry) => Some(Found { entry, form: book().entries[entry].forms.start, chance: 1.0, near: 1.0 }.reply()),
            Whose::Declared(id) => answers::find(id).map(|note| Answer { also: figures_shown(note, &words_of(question), board), ..note_answer(note) }),
        }
    }

    fn row(self) -> Option<(String, String)> {
        match self {
            Whose::Entry(entry) => Some(Found { entry, form: 0, chance: 1.0, near: 1.0 }.row()),
            Whose::Declared(id) => answers::find(id).map(|note| (note.title.clone(), note.title.clone())),
        }
    }

    /// Whose the answer is that she would give: a note, or an entry of the bank.
    fn of(answer: &Answer, voice: &str) -> Option<Self> {
        // The coach speaks with the voice of a note at times, and says more than the note.
        if let Some(note) = answers::find(voice).filter(|note| note.title == answer.title) {
            return Some(Whose::Declared(note.id.as_str()));
        }
        let is_it = |entry: &Entry| entry.title == answer.title && entry.says == answer.also;
        voice.starts_with("known-").then(|| book().entries.iter().position(is_it).map(Whose::Entry)).flatten()
    }
}

/// So much more probable has another answer to be than the one she would give, for it to take its place. A note she is sure of has her
/// graded questions behind it, which these signs do not see, and lines of Rust, a lesson and her voice, which an entry of the bank has not.
const MORE_THAN_A_GUESS: f32 = 0.05;
const MORE_THAN_SURE: f32 = 0.1;
const AN_ENTRY_FOR_A_NOTE: f32 = 0.2;

/// A plan that nobody wished for, and a table that is shown as a guess, gives way to what is as probable as this.
const IN_PLACE_OF_A_PLAN: f32 = 0.4;

/// Whether somebody asks what a thing is built of: "Lia, need list for visitor counter with Pico", "what parts do I need for a vehicle
/// alarm".
fn asks_for_parts(words: &[String]) -> bool {
    const PARTS: [&str; 6] = ["part", "parts", "component", "components", "materials", "list"];
    const GETS: [&str; 12] = ["need", "needs", "buy", "order", "get", "purchase", "suggest", "recommend", "required", "necessary", "what", "which"];
    let stands = |list: &[&str]| words.iter().any(|word| list.contains(&word.as_str()));
    stands(&PARTS) && stands(&GETS)
}

/// Whether somebody wishes to build a thing: "I want to build a burglar alarm with an ESP32 and a PIR sensor, where do I begin?"
fn wishes_to_build(words: &[String]) -> bool {
    const BUILDS: [&str; 10] = ["build", "building", "make", "making", "create", "creating", "construct", "constructing", "design", "designing"];
    const WISHES: [&str; 10] = ["want", "wish", "like", "plan", "planning", "going", "decided", "trying", "begin", "start"];
    let stands = |list: &[&str]| words.iter().any(|word| list.contains(&word.as_str()));
    stands(&BUILDS) && stands(&WISHES)
}

/// Whether the plan she would show is one that nobody wished for. "How can I make the piano code run faster" names a piano, and is no
/// wish for one, and "can I use the ESP32 for this project" is no question for ideas. Of 65 plans at sentences of a class the teacher
/// found 13 that gave what was wanted, and those were asked for parts or were a wish to build.
fn is_no_wish_for_a_plan(voice: &str, question: &str) -> bool {
    let words = flat_words(question);
    let is_short = words.len() < 6;
    match voice {
        "project-ideas" => !words.iter().any(|word| matches!(word.as_str(), "idea" | "ideas" | "projects" | "build" | "make")),
        "project-cost" => false,
        "plan-project" => !asks_for_parts(&words),
        _ => voice.starts_with("project-") && !is_short && !asks_for_parts(&words) && !wishes_to_build(&words),
    }
}

/// A line of the notebook that is as probable as this, and more so than her own, stands below a note that keeps its place, if it has a word
/// of the question that the note leaves out.
const A_PAGE: f32 = 0.6;

/// What may be said to a question and how probable it is that each answers it, for study.
pub(in crate::tutor) fn studied(asked: &decide::Asked) -> Vec<(String, f32)> {
    let title = |one: &Meant| match one.whose {
        Whose::Entry(entry) => format!("bank: {}", book().entries[entry].title),
        Whose::Declared(id) => id.to_string(),
    };
    read(asked, None, heart::is_a_sentence(asked.read_as())).iter().map(|one| (title(one), one.chance)).collect()
}

/// From here on two questions are the same one, but for a mark or the size of a letter.
const THE_SAME_QUESTION: f32 = 0.985;

/// Whether what she would say is stored with the very question that was asked. Then nothing has to be weighed.
fn is_asked_itself(own: Whose, asked: &decide::Asked) -> bool {
    let (Some(raw), Some(bank), Some(declared)) = (asked.vector(), numbers(), sense::declared()) else { return false };
    let is_near = |near: f32| near >= THE_SAME_QUESTION;
    match own {
        Whose::Entry(entry) => book().entries[entry].forms.clone().any(|form| is_near(bank.near_of(form, raw))),
        Whose::Declared(id) => ways().iter().enumerate().filter(|(_, (of, _))| of == id).any(|(way, _)| is_near(sense::dot(raw, declared.vector(way)))),
    }
}

/// Whether an answer is made of more than a note or an entry: it is about the sketch or the board that is open or was named, it is a program
/// that was written for a wish, a part or a word of the libraries, or a question back that waits for its answer. No line that is stored has as
/// much.
fn is_more_than_words(answer: &Answer) -> bool {
    let names_the_board = answer.also.contains("You named the ");
    let is_of_what_is_open = answer.line.is_some() || answer.show_board || !answer.pins.is_empty() || answer.simulate || names_the_board;
    let is_made_for_it = answer.practice.is_some() || answer.change.is_some() || answer.on_a_strip.is_some() || !answer.bands.is_empty();
    let is_of_a_library = answer.library.is_some() || answer.kit.is_some();
    is_of_what_is_open || is_made_for_it || is_of_a_library || answer.can_revise() || answer.clarification_hint().is_some()
}

/// What answers a whole sentence best is said, or shown as a guess. Her cards with wires and lines, her tables and her small talk stay as
/// they are: nothing that is stored has so much to it.
pub(in crate::tutor) fn weigh_in(answer: Answer, question: &str, board: &Board) -> Answer {
    if answer.goes_on_from.is_some() || is_more_than_words(&answer) || !names_a_thing(question) {
        return answer;
    }
    let voice = answer.voice.as_deref().and_then(|voice| voice.strip_prefix("ask/")).unwrap_or_default().to_string();
    let own = Whose::of(&answer, &voice);
    let is_open = asks_or_stops(&answer);
    let is_a_plan = voice.starts_with("project-") || voice == "plan-project";
    let is_weak = is_no_wish_for_a_plan(&voice, question) || answer.guess && own.is_none() && !is_a_card(&answer) && !voice.starts_with("talk-");
    if is_a_plan && !is_weak {
        return answer;
    }
    if !is_open && !is_weak && own.is_none() {
        return answer;
    }
    let is_whole = heart::is_a_sentence(question);
    // "Help with i2c error" says too little for any answer: there a choice is better.
    let wants_a_choice = is_open && !is_whole && says_little(question);
    let asked = decide::Asked::of(question, board);
    // The judge of short questions compares two of them word by word. Where it is sure that a stored one asks for the same, it is right more
    // often than this net: "what does router do in a network" had come to how a board joins the Wi-Fi. But "how to blink an led using esp32"
    // is stored too, and a note of hers has the lines for it.
    let is_an_entry = matches!(own, Some(Whose::Entry(_)));
    if !answer.guess && !(is_an_entry && asks_how(question)) && own.is_some_and(|own| is_asked_itself(own, &asked)) {
        return answer;
    }
    let is_settled = !answer.guess && is_an_entry && !is_whole && !asks_how(question);
    let found = read(&asked, own, is_whole);
    let Some(best) = found.first() else { return answer };
    let judge = judge();
    let hers = own.and_then(|own| found.iter().find(|one| one.whose == own)).map_or(0.0, |one| one.chance);
    let needed = match own {
        _ if is_weak => IN_PLACE_OF_A_PLAN,
        Some(Whose::Entry(_)) if matches!(best.whose, Whose::Declared(_)) => hers - A_NOTE_HAS_MORE,
        Some(Whose::Declared(_)) if matches!(best.whose, Whose::Entry(_)) && (answer.put || !answer.guess) => hers + AN_ENTRY_FOR_A_NOTE,
        Some(_) if answer.guess => hers + MORE_THAN_A_GUESS,
        Some(_) => hers + MORE_THAN_SURE,
        // At a sentence of daily life she keeps to the question, unless what is stored fits it well.
        None if asked.vector().is_some_and(|vector| !heart::is_of_her_world(vector, has_a_strange_word(question))) => judge.said,
        None => judge.shown,
    };
    let is_other = own != Some(best.whose) && !wants_a_choice && !is_settled;
    if let Some(said) = best.whose.reply(question, board).filter(|said| is_other && best.chance >= needed && said.title != answer.title) {
        let guess = !best.is_sure();
        let own = Some((answer.title.clone(), answer.title.clone())).filter(|_| !is_open);
        let beside = found.iter().skip(1).filter(|one| one.chance >= judge.offered).filter_map(|one| one.whose.row()).take(2);
        let mut shown = BTreeSet::from([said.title.clone()]);
        let mut related: Vec<(String, String)> = said.related.iter().cloned().chain(beside).chain(own).chain(answer.related).collect();
        related.retain(|(title, _)| shown.insert(title.clone()));
        related.truncate(4);
        return Answer { guess, related, lessons: answer.lessons, ..said };
    }
    if own.is_none() {
        if !is_open {
            return answer;
        }
        // She asks or stops, and what is most probable stands first among the choices.
        let mut shown = BTreeSet::new();
        let likely = found.iter().filter(|one| one.chance >= judge.offered).filter_map(|one| one.whose.row()).take(3);
        let mut related: Vec<(String, String)> = likely.chain(answer.related).collect();
        related.retain(|(title, _)| shown.insert(title.clone()));
        related.truncate(4);
        // "Can you draw me a map of the solar system" is no question of which: nothing she has comes near it. And "help with i2c error" is one.
        let begins = match answer.voice.as_deref() {
            Some("ask/which-one") if is_whole => Some(begun("I have no note on that yet", "unknown").in_the_manner(Manner::Unknown)),
            Some("ask/unknown") if wants_a_choice && best.chance >= judge.shown => Some(begun("Which of these do you mean?", "which-one").in_the_manner(Manner::Choose)),
            _ => None,
        };
        return match begins {
            Some(begins) => Answer { related, lessons: answer.lessons, rows: answer.rows, ..begins },
            None => Answer { related, ..answer },
        };
    }
    // She keeps to her own, is as sure of it as it deserves, and what else may be meant stands below.
    let asked_for = told_words(question);
    let of_her_own = told_by(&asked_for, &told_in_a_note(&answer, &voice), book()).0;
    let tells_more = |entry: &Entry| told_by(&asked_for, &told_words(&format!("{} {}", entry.title, entry.says)), book()).0 - of_her_own >= LEFT_OUT;
    let page = found.iter().filter(|one| one.chance >= A_PAGE.max(hers) && own != Some(one.whose)).find_map(|one| match one.whose {
        Whose::Entry(at) => Some(&book().entries[at]).filter(|entry| tells_more(entry)).map(|entry| (entry.title.to_string(), entry.says.to_string())),
        Whose::Declared(_) => None,
    });
    let noted = answer.noted.or(page.filter(|(title, _)| *title != answer.title));
    let mut shown = BTreeSet::from([answer.title.clone()]);
    shown.extend(noted.iter().map(|(title, _)| title.clone()));
    let beside = found.iter().filter(|one| one.chance >= judge.shown && own != Some(one.whose)).filter_map(|one| one.whose.row()).take(2);
    let mut related: Vec<(String, String)> = beside.chain(answer.related).collect();
    related.retain(|(title, _)| shown.insert(title.clone()));
    related.truncate(4);
    // A note that her own net is sure of at a few words is said, whatever this net makes of it: nine of ten of those are right.
    let is_sure = found.iter().find(|one| own == Some(one.whose)).is_some_and(Meant::is_sure);
    let guess = !is_sure && (answer.guess || is_whole || is_an_entry);
    Answer { guess, noted, related, ..answer }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(value: &serde_json::Value) -> f32 {
        value.as_f64().unwrap() as f32
    }

    /// The scripts that taught the net count the signs in Python. Both must come to the same.
    #[test]
    fn the_net_is_the_one_of_the_study() {
        let read: serde_json::Value = serde_json::from_str(include_str!("../../../evaluation/sentences-reference.json")).expect("the reference reads");
        assert_eq!(read["forms"].as_u64(), Some(forms().len() as u64), "write evaluation/sentences-reference.json anew with the bank");
        for case in read["cases"].as_array().unwrap() {
            let (sentence, stored) = (case["sentence"].as_str().unwrap(), case["stored"].as_str().unwrap());
            let others = [number(&case["others"][0]), number(&case["others"][1])];
            let more = [number(&case["raw"]), f32::from(u8::from(case["note"].as_bool().unwrap())), number(&case["word"]), number(&case["ahead"])];
            let signs = signs_of(sentence, stored, number(&case["near"]), others, number(&case["second"]), number(&case["hers"]), more);
            let chance = judge().net.chance(&signs);
            assert!((chance - number(&case["chance"])).abs() < 0.01, "{sentence} | {stored}: {chance}, not {}", case["chance"]);
        }
    }

    #[test]
    fn the_net_and_the_step_are_whole() {
        let judge = judge();
        assert!(judge.net.is_whole(SIGNS.len() + MORE_SIGNS));
        assert!(1.0 > judge.said && judge.said > judge.shown && judge.shown > judge.offered && judge.offered > 0.0);
        if sense_ready().is_some() {
            let step = sense::sentence_step().expect("answers/sentence-step.bin reads and belongs to this encoder");
            let mut numbers = vec![0.0; sense::WIDTH];
            numbers[7] = 1.0;
            let length = step.taken(&numbers).iter().map(|number| number * number).sum::<f32>();
            assert!((length - 1.0).abs() < 1e-3, "{length}");
        }
    }

    fn asked(question: &str) -> Answer {
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        ask(question, Context { board, source: "", help: None, problem: None, lesson: None })
    }

    /// Each of these was "I have no note on that yet" or a question back, with the answer in the notebook.
    #[test]
    fn a_whole_sentence_finds_the_question_in_it() {
        if sense_ready().is_none() || !judge_at_work() {
            return;
        }
        for (sentence, wanted) in [
            ("We are creating a graphical interface for our class project, so could you show me some sample Arduino code for using a TFT display?", "tft"),
            ("I am starting a robotics assignment and would like to learn some general knowledge about how a DC motor functions for my build.", "motor"),
            ("We are building a water monitoring system for our lab project, so what is the typical accuracy percentage range of a flow sensor?", "flow"),
        ] {
            let answer = asked(sentence);
            let words = format!("{} {} {}", answer.title, answer.text, answer.also).to_lowercase();
            assert!(!asks_or_stops(&answer) && words.contains(wanted), "{sentence}: {} {:?} {words}", answer.title, answer.voice);
        }
        for sentence in ["How can I make a healthy dinner with eggs spinach and rice for my kids?", "Is it possible to use a cable tie to hold my kitchen tongs together?"] {
            let answer = asked(sentence);
            assert!(asks_or_stops(&answer), "{sentence}: {} {:?}", answer.title, answer.voice);
        }
    }

    /// A note she is sure of keeps its place before what is as probable, and what else may be meant stands below it.
    #[test]
    fn a_sure_note_gives_way_only_to_what_is_more_probable() {
        if sense_ready().is_none() || !judge_at_work() {
            return;
        }
        for (sentence, note) in [
            ("whats a pac and why is it different from a hal", "ask/hal-pac"),
            ("what is a memory.x file and why does the linker need it", "ask/linker-memory"),
            ("what is a static variable and why do i have to mark it as safe", "ask/rust-static"),
            ("how do i know which pin is which on my board", "ask/what-pin-is-this"),
        ] {
            assert_eq!(asked(sentence).voice.as_deref(), Some(note), "{sentence}: {}", asked(sentence).title);
        }
    }
}
