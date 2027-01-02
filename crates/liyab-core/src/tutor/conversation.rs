//! Round 25: a question that goes on from the one before it.
//!
//! "How do I use a servo?" "Make it go back and forth." "Can I use two?" "Why does it shake?" "Give me the full code." Nobody
//! names the servo again, and until 28 December 2026 every second of these was lost: she saw the answer before, and not what
//! had been asked. A search through ten thousand real conversations (`docs/research/37-a-question-goes-on.md`) finds two kinds.
//!
//! - **It wants something of what was just said,** and names nothing: more of it, in simpler words, shorter, the whole program,
//!   what each line does, the wires, the parts. There are some twenty such wishes and thousands of ways to put them. A small
//!   judge knows them (`answers/goes-on.bin`, made by `docs/research/round25/goes_on.py`), as another one knows the questions
//!   about the window.
//! - **It asks something new of the same thing,** and is short: "can I use two". It is read once by itself and once behind the
//!   question before it, and the reading that finds a surer answer is taken. A question that stands by itself is left alone.

use super::decide::{Asked, Weighed};
use super::wires::Carries;
use super::*;
use crate::sense;

/// What is wanted of the last answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Act {
    More,
    Simpler,
    Shorter,
    Example,
    Code,
    ExplainCode,
    Why,
    Meaning,
    HowToUse,
    AnotherWay,
    Wrong,
    NotWorking,
    Wires,
    Parts,
    Lesson,
    OtherPin,
    Faster,
    Slower,
    WhichBetter,
    Cost,
    Necessary,
    WillItWork,
    NewTopic,
    First,
    Second,
    Third,
    Good,
    /// "Are you sure about that?"
    Sure,
    /// "Is it hard?", "will I manage that as a beginner?"
    Hard,
    /// "Where can I get one?"
    Buy,
    /// "What can I build with it?"
    Build,
}

/// The names the judge has for them.
const NAMES: &[(&str, Act)] = &[
    ("more", Act::More),
    ("simpler", Act::Simpler),
    ("shorter", Act::Shorter),
    ("example", Act::Example),
    ("code", Act::Code),
    ("explain-code", Act::ExplainCode),
    ("why", Act::Why),
    ("meaning", Act::Meaning),
    ("how-to-use", Act::HowToUse),
    ("another-way", Act::AnotherWay),
    ("wrong", Act::Wrong),
    ("not-working", Act::NotWorking),
    ("wires", Act::Wires),
    ("parts", Act::Parts),
    ("lesson", Act::Lesson),
    ("other-pin", Act::OtherPin),
    ("faster", Act::Faster),
    ("slower", Act::Slower),
    ("which-better", Act::WhichBetter),
    ("cost", Act::Cost),
    ("necessary", Act::Necessary),
    ("will-it-work", Act::WillItWork),
    ("new-topic", Act::NewTopic),
    ("first", Act::First),
    ("second", Act::Second),
    ("third", Act::Third),
    ("good", Act::Good),
];

/// Words that name nothing: a question of these alone says nothing without the one before it.
const PLAIN: &str = "a about actually add added advantage advantages after again ah all already also always am amazing an and another \
    answer answers any anything are arent as at awesome basically be been before begin beginner beginners being best \
    better between bit board both bottom break breaks brief briefly broken build builds built burn burns but buy by \
    called calls can cannot cant change changed changes cheap cheaper check child choose circuit clarify clear \
    clearer code codes complete component components concise confused confusing connect connected connecting \
    connection connections cons continue cool copy correct cost costs could couldnt dangerous deeper delay depth \
    describe detail detailed details diagram did didnt difference differences different difficult disadvantage \
    disadvantages do does doesnt doing done dont double down draw drawing during each easier easy elaborate else end \
    entire error errors even ever every everything exactly example examples expand expensive explain explained \
    explaining explanation fail failed fails false fast faster few finish finished first five fix fixed fixing for \
    from full general get gets gimme give given gives giving go goes going gone good got great had half happen \
    happened happens hard harder hardware has hasnt have havent having he hello help helpful helps her here hey hi \
    his hmm how hows huh i id idea ideas if im important in incorrect instead into is isnt issue issues it its ive \
    just keep keeps failing kid know known knows last learn least less lesson lessons life like line lines little long longer look \
    looks lot lots made make makes making many material materials may maybe me mean meaning means meant method \
    middle might mine mistake mistakes more most much must my name names necessary need needed needs never next nice \
    no none nope not nothing now number of off often oh ok okay old on one ones only onto option options or other \
    others our out over part parts paste perfect perhaps picture piece pin pins place please pls plug plz po point \
    points possible possibly practical practice prefer press previous problem problems program pros provide put puts \
    question questions quick quicker quickly real really reason reasons recommend recommended red remove removed \
    replace rewrite right run runs safe said same sample samples say saying schematic script second see sense \
    sentence sentences shall she short shorter should shouldnt show shown shows similar simple simpler simplify \
    simply sketch sketches slow slower snippet so some something sometimes sorry specific speed start step steps \
    still stop stuck suggest suggestion suggestions summarize summary sure take taken takes talk teach tell terms \
    test tests than thank thanks that thats the their them then there theres these they thing things think third \
    this those thought three thx time times to told too took top tried true try trying tutorial tutorials twice two \
    ty u unclear under understand understood up upload us use used useful uses using verify version very wait waits \
    want wanted wants was wasnt way ways we well were what whatever whats when where wheres which who whole whom \
    whose why will wire wires wiring with without wont word words work worked working works world worse worst worth \
    would wouldnt wow write written wrong yeah year years yep yes yet you your youre";

/// How likely a wish has to be before she takes it for one: where every word is plain, where one is unknown to her (a word
/// of Tagalog, or a slip), and where the question names a thing.
const PLAINLY: f32 = 0.25;
const IN_ANOTHER_LANGUAGE: f32 = 0.42;
const WITH_A_STRANGE_WORD: f32 = 0.55;
const WITH_A_NAME: f32 = 0.93;

/// From here on an answer that was found with the question before it is said. "Why?" says so little that it takes more.
const SURE: f32 = 0.55;
const SURE_OF_PLAIN_WORDS: f32 = 0.75;
const SURE_OF_ITSELF: f32 = 0.85;
/// How sure a note has to be of a question that says all of it itself, to come before what is usual for the thing that was spoken of.
const SURE_AND_WHOLE: f32 = 0.95;
/// How near a sentence of the last answer has to come to a question to be the one that answers it.
const IN_THERE: f32 = 0.37;
const IN_ITS_OWN_WORDS: f32 = 0.25;
/// And how near where the note as a whole says little for it.
const NEAR_ENOUGH_ALONE: f32 = 0.43;
/// A question of more words than this says itself what it is about.
const SHORT: usize = 12;
/// How long the question behind an answer may grow.
const LONGEST: usize = 150;

fn is_plain(word: &str) -> bool {
    static WORDS: OnceLock<BTreeSet<&'static str>> = OnceLock::new();
    word.len() < 2 || WORDS.get_or_init(|| PLAIN.split_ascii_whitespace().collect()).contains(word)
}

/// Every word that names something she knows: in the title of a note, in a way it is asked for, or in the name of a part.
fn is_a_name(word: &str) -> bool {
    static NAMED: OnceLock<BTreeSet<String>> = OnceLock::new();
    NAMED
        .get_or_init(|| {
            let mut named = BTreeSet::new();
            for note in answers::all() {
                for text in std::iter::once(note.title.as_str()).chain(note.ask.split('|')).chain(note.subject.iter().map(String::as_str)) {
                    named.extend(words_of(text));
                }
            }
            for card in wires::parts().cards.iter().chain(&projects::projects().cards) {
                named.extend(words_of(&card.name));
            }
            for library in KIT_LIBRARIES {
                named.extend(words_of(library.name).into_iter().chain(words_of(library.word)));
            }
            named.retain(|word| !is_plain(word));
            named
        })
        .contains(word)
}

/// The words of a question without the marks of short forms: "don't" is dont.
fn said_words(question: &str) -> Vec<String> {
    words_of(&question.replace(['\'', '\u{2019}'], ""))
}

/// The words that name what a question is about.
fn telling(question: &str) -> Vec<String> {
    let words = said_words(question);
    let short = names_a_short(&words);
    words.into_iter().filter(|word| !is_plain(word) || short && word == "short").collect()
}

/// "Fix the short", "is this a short": a short circuit, and no wish for fewer words.
fn names_a_short(words: &[String]) -> bool {
    matches!(words, [.., before, last] if last == "short" && matches!(before.as_str(), "the" | "a" | "this" | "my"))
}

impl Answer {
    /// The answer that is spoken of when this one was a thank you: the one before it.
    fn spoken_of(&self) -> &Answer {
        self.before.as_deref().unwrap_or(self)
    }

    fn is_small_talk(&self) -> bool {
        self.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/talk-"))
    }

    /// Whether she had nothing to say, or asked which of a few things is meant.
    fn found_nothing(&self) -> bool {
        matches!(self.manner, Manner::Unknown | Manner::Choose)
    }

    /// The same, or what she said is only her best guess.
    fn is_unsure(&self) -> bool {
        self.found_nothing() || self.guess
    }

    /// What she offers when she is unsure, a guess first.
    fn offers(&self) -> Vec<(String, String)> {
        let guess = self.guess.then(|| (self.title.clone(), self.title.clone()));
        guess.into_iter().chain(self.related.iter().cloned()).collect()
    }
}

/// What was asked is kept with its answer, for the question that comes next. A thank you hands on what was spoken of.
pub(super) fn remember(answer: &mut Answer, question: &str, previous: Option<&Answer>) {
    let last = previous.map(Answer::spoken_of).filter(|last| !last.asked.is_empty());
    if answer.asked.is_empty() {
        answer.asked = taglish::in_english(&small_talk::without_manners(question)).into_owned();
    }
    let hands_on = answer.is_small_talk() || (answer.found_nothing() && (answer.goes_on_from.is_some() || telling(question).is_empty()));
    if let Some(last) = last.filter(|_| hands_on) {
        let mut kept = last.clone();
        kept.before = None;
        answer.before = Some(Box::new(kept));
    }
    // The card of a part has a note behind it, and that one was not said yet.
    let said = answer.voice.as_deref().and_then(|voice| voice.strip_prefix("ask/")).and_then(answers::find);
    if let Some(note) = said {
        if !answer.told.contains(&note.id.as_str()) {
            answer.told.push(note.id.as_str());
        }
    }
    answer.may_be_asked = may_be_asked(answer);
}

/// The answer to a question that goes on from the one before. Nothing when it stands by itself.
pub(super) fn goes_on(question: &str, cx: &Context<'_>, previous: Option<&Answer>) -> Option<Answer> {
    let last = previous?;
    // She waits for a detail of a plan, or the plan is still to be changed: that has rules of its own (`coach/revision.rs`).
    if last.clarification_hint().is_some() || last.can_revise() {
        return None;
    }
    let said = small_talk::without_manners(question);
    let read = taglish::in_english(&said);
    let about = last.spoken_of();
    // A row of hers that is pressed asks for a title, and stands by itself.
    let plainly = question.trim().trim_end_matches('?');
    let is_a_row = answers::all().iter().any(|note| note.title.trim_end_matches('?').eq_ignore_ascii_case(plainly)) || next::by_title(plainly).is_some();
    if is_a_row {
        return None;
    }
    if about.asked.is_empty() || said_words(&read).is_empty() || said_words(&read).len() > SHORT {
        return None;
    }
    // The same question once more has the same answer.
    if said_words(&read) == said_words(&about.asked) {
        return None;
    }
    // "Yeah, I will try that": the "yeah" is no manners here, and says that it is well.
    let wish = act_of(&said, &read).or_else(|| act_of(question.trim(), question.trim()).filter(|(act, _)| said != question.trim() && *act == Act::Good));
    if let Some(row) = wish.and_then(|(act, _)| row_of(act, last)) {
        return Some(answered(&row, *cx, None));
    }
    // A hello and a thank you are answered in kind, as before. "That is wrong" is one of them, and gets a second guess.
    if let Some(mut answer) = small_talk::reply(question, previous).or_else(|| small_talk::reply(&read, previous)) {
        if answer.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/talk-wrong")) {
            answer.related = second_guesses(about, cx);
        }
        return Some(answer);
    }
    if says_again(&read) {
        let mut again = about.clone();
        again.goes_on_from = Some(about.asked.clone());
        return Some(again);
    }
    // What is open in the editor is another thing than what she showed.
    if is_of_the_sketch(&read) {
        return None;
    }
    // "Which pins can do it" may be a wish for another pin, and there may be a note on just that.
    if let Some(mut answer) = on_another_board(about, &read, cx) {
        goes_on_from(&mut answer, about, &read, false);
        return Some(answer);
    }
    // Round 27: "does it have Wi-Fi", after a word on a board, and "how do I connect the first one", after two things side by side.
    if let Some(mut answer) = of_the_same_board(about, &read, cx).or_else(|| of_one_of_two(about, &read, cx)) {
        goes_on_from(&mut answer, about, &read, true);
        return Some(answer);
    }
    // "How does it work", "is it digital or analog", asked of the part that was spoken of. What it needs, and what can stand
    // in its place, is said where the table of the usual questions has nothing nearer.
    // "How do I tell if the board is dead", after a word on an LED, is asked of the board.
    let is_of_the_board = {
        let words = said_words(&read);
        let names_it = words.windows(2).any(|pair| matches!(pair[0].as_str(), "the" | "my" | "this" | "is" | "a") && matches!(pair[1].as_str(), "board" | "boards"));
        names_it && !words.iter().any(|word| matches!(word.as_str(), "it" | "its" | "them"))
    };
    let of_the_part = |tells: fn(&str) -> Option<Answer>| {
        let mut answer = part_of(about).filter(|_| !is_of_the_board).and_then(|part| tells(&with_the_subject(&read, &part.name)))?;
        goes_on_from(&mut answer, about, &read, true);
        Some(answer)
    };
    let of_it = || of_the_part(about_parts::answer).or_else(|| the_usual(about, &read, wish.map(|(act, _)| act), cx)).or_else(|| of_the_part(about_parts::more));
    // "What is an actuator", after a word on a servo, names its own thing. "What is a broker", after one on MQTT, stands in what was said.
    let names_its_own = beside::asks_what_it_is(&read) && answered(&read, *cx, None).voice != about.voice;
    if let Some(answer) = (!names_its_own).then(of_it).flatten() {
        return Some(answer);
    }
    // She asked which of a few is meant, and is asked for more on it, or for the code: the first of them is taken.
    let chosen = wish.filter(|_| about.manner == Manner::Choose).and_then(|_| about.related.first()).map(|(_, row)| {
        let mut first = answered(row, *cx, None);
        remember(&mut first, row, None);
        first
    });
    let about = chosen.as_ref().unwrap_or(about);
    if let Some((act, chance)) = wish {
        // "Why is my reading always zero", after a word on a capacitor, which has no usual trouble: there is a note on just that.
        if matches!(act, Act::NotWorking) && next::trouble_of(about).is_none() {
            let alone = ByItself::of(&read, cx, about);
            if alone.sure >= SURE_AND_WHOLE && alone.stands() {
                return Some(alone.answer);
            }
        }
        let gives_way = chance < 0.7 || matches!(act, Act::OtherPin | Act::HowToUse | Act::AnotherWay | Act::WillItWork);
        if gives_way {
            let alone = ByItself::of(&read, cx, about);
            // "Where are the examples" is no wish for one.
            if chance < 0.7 && alone.stands() {
                return Some(alone.answer);
            }
            let seen = readings(&read, alone, cx, about);
            // What is found for the wish alone is about something else: "example" is no question about the Examples list.
            let alone_note = seen.alone.note.map(|(id, _)| id);
            let named = match taken(&seen) {
                Taken::Whole(sure) if sure >= 0.85 => Some(seen.whole.0),
                Taken::WithSubject(sure) if sure >= 0.85 => seen.with_subject.first().filter(|(note, _)| alone_note != Some(note.id.as_str())).map(|(note, _)| note_answer(note)),
                _ => None,
            };
            if let Some(mut answer) = named {
                goes_on_from(&mut answer, about, &read, true);
                return Some(answer);
            }
        }
        if let Some(mut answer) = act.of(about, &read, cx) {
            goes_on_from(&mut answer, about, &read, false);
            return Some(answer);
        }
    }
    let wants_something = wish.is_some_and(|(_, chance)| chance >= 0.7);
    if let Some(answer) = together(&read, wants_something, cx, about).filter(|answer| !answer.found_nothing() || wish.is_none()) {
        return Some(answer);
    }
    // "Why?" with no note that says it: she says so, and where it goes on.
    let is_a_wish = wish.is_some_and(|(act, _)| matches!(act, Act::Why | Act::Meaning | Act::HowToUse | Act::Necessary | Act::WhichBetter | Act::AnotherWay));
    if !is_a_wish || !telling(&read).is_empty() {
        return None;
    }
    let mut answer = match wish {
        Some((Act::Meaning, _)) => simpler(about),
        _ => None,
    }
    .or_else(|| not_said(about))?;
    goes_on_from(&mut answer, about, &read, false);
    Some(answer)
}

/// "Explain my code", "what is wrong with my sketch": what is open in the editor, whatever was spoken of.
pub(super) fn is_of_the_sketch(question: &str) -> bool {
    said_words(question).windows(2).any(|pair| {
        matches!(pair[0].as_str(), "my" | "our" | "mine") && matches!(pair[1].as_str(), "code" | "sketch" | "program" | "project" | "error")
    })
}

/// "How many can I connect", "it shakes", "does it need its own power": the usual next question about the thing that was
/// spoken of stands in a table (`answers/next.toml`).
fn the_usual(about: &Answer, question: &str, wish: Option<Act>, cx: &Context<'_>) -> Option<Answer> {
    let is_of_what_was_shown = match wish {
        // What is wanted of a program she put together is wanted of its lines.
        Some(Act::Faster | Act::Slower | Act::OtherPin | Act::Code | Act::ExplainCode | Act::Example | Act::AnotherWay) => is_a_program(about),
        // A build that failed is the reason why it does not work.
        Some(Act::NotWorking) => cx.help.is_some(),
        _ => false,
    };
    if is_of_what_was_shown {
        return None;
    }
    // "How come it doesn't work": the thing has its own usual reasons.
    let trouble = || next::trouble_of(about).filter(|_| matches!(wish, Some(Act::NotWorking)));
    let found = next::after(about, question).filter(|(_, near)| *near >= next::NEAR);
    // "How can I blink faster" is near to "how do I blink two", and by itself it has an exact answer. "Is the board broken", after a
    // word on an LED, comes near to "is it broken", and there is a note on the board.
    let has_its_own = |usual: &next::Next| {
        let alone = ByItself::of(question, cx, about);
        let is_of_another = !alone.points && !alone.is_weak && alone.sure >= SURE_AND_WHOLE && leaves_out(usual, question);
        alone.is_of_the_sketch || is_of_another || alone.is_by_rule && !alone.points && !alone.is_a_wish
    };
    let usual = found.filter(|(usual, near)| *near >= 0.9 || !has_its_own(usual)).map(|(usual, _)| usual).or_else(trouble)?;
    // It is what she said just now: then the sentence that says it.
    let was_said = usual.note().is_some_and(|note| about.voice == Some(note.voice()));
    let mut answer = if was_said { in_what_was_said(about, question)? } else { usual.reply() };
    goes_on_from(&mut answer, about, question, true);
    Some(answer)
}

/// Whether a usual question says nothing of a thing that the one that was asked names: "the board", "the serial monitor".
fn leaves_out(usual: &next::Next, question: &str) -> bool {
    let its_words = words_of(&usual.in_words());
    let is_said = |word: &String| its_words.iter().any(|known| known == word || known.strip_suffix('s') == Some(word.as_str()) || word.strip_suffix('s') == Some(known.as_str()));
    let boards = said_words(question).into_iter().filter(|word| matches!(word.as_str(), "board" | "boards"));
    telling(question).into_iter().chain(boards).any(|word| !is_said(&word))
}

/// She has said what she knows of it, and names what goes on from there.
fn not_said(about: &Answer) -> Option<Answer> {
    let rows = as_rows(&beside_it(about));
    let lesson = lesson_of(about);
    if rows.is_empty() && lesson.is_none() {
        return None;
    }
    let name = if lesson.is_some() { "not-said" } else { "beside-it" };
    Some(Answer { lesson, related: rows, ..begun(about.title.clone(), name).in_the_manner(Manner::Tool) })
}

/// The answer belongs to what was spoken of: its question, and the notes that were said since.
fn goes_on_from(answer: &mut Answer, about: &Answer, question: &str, adds: bool) {
    answer.asked = if adds { joined(&about.asked, question) } else { about.asked.clone() };
    answer.goes_on_from = Some(about.asked.clone());
    for note in &about.told {
        if !answer.told.contains(note) {
            answer.told.push(note);
        }
    }
}

/// What can be asked of an answer with lines, for the buttons under it: what each says, and the question it asks.
fn may_be_asked(answer: &Answer) -> Vec<(&'static str, &'static str)> {
    let Some((lines, whole)) = lines_of(answer) else {
        return Vec::new();
    };
    let was_told = answer.voice.as_deref().is_some_and(|voice| matches!(voice, "ask/line-by-line" | "ask/one-line"));
    let mut asks = Vec::new();
    if !was_told && line_by_line::told(&lines).is_some() {
        asks.push(("Line by line", "explain the code line by line"));
    }
    if answer.practice.is_none() && (whole || alone_in_a_loop(answer, &lines).is_some()) {
        asks.push(("Whole sketch", "give me the full code"));
    }
    asks
}

/// Two questions as one. What grew too long keeps its beginning, which names the thing, and its end.
fn joined(before: &str, question: &str) -> String {
    let before = before.trim().trim_end_matches(['?', '.', '!', ',']);
    let whole = format!("{before}, {question}");
    if whole.len() <= LONGEST {
        return whole;
    }
    let first = before.split(", ").next().unwrap_or(before);
    let short = format!("{first}, {question}");
    if short.len() <= 2 * LONGEST { short } else { question.to_string() }
}

/// "Rust code for it", "how do I do that in Rust": all of it is Rust here, and the word names no thing. Nothing where it
/// is not said like that, or where no more is said.
fn without_rust(question: &str) -> Option<String> {
    let words: Vec<&str> = question.split_whitespace().collect();
    let plain = |word: &str| word.trim_matches(|letter: char| !letter.is_alphanumeric()).to_lowercase();
    let at = words.iter().position(|word| plain(word) == "rust")?;
    let is_of_a_program = words.get(at + 1).is_some_and(|next| matches!(plain(next).as_str(), "code" | "program" | "example" | "sketch" | "version" | "lines"));
    let is_in_it = at > 0 && plain(words[at - 1]) == "in";
    let from = if is_in_it { at - 1 } else { at };
    let left: Vec<&str> = words.iter().enumerate().filter(|(index, _)| !(from..=at).contains(index)).map(|(_, word)| *word).collect();
    ((is_of_a_program || is_in_it) && left.len() >= 2).then(|| left.join(" "))
}

/// Which wish it is, when it is one, and how likely that is.
fn act_of(said: &str, read: &str) -> Option<(Act, f32)> {
    if let Some(plain) = without_rust(read) {
        return act_of(&without_rust(said).unwrap_or_else(|| said.to_string()), &plain);
    }
    let words = said_words(read);
    // "In Rust?", and no more.
    let says_only_rust = words.iter().any(|word| word == "rust") && words.iter().all(|word| matches!(word.as_str(), "in" | "with" | "using" | "rust" | "code" | "please"));
    if says_only_rust && words.len() <= 4 {
        return Some((Act::Code, 1.0));
    }
    let has = |list: &str| words.iter().any(|word| list.split_ascii_whitespace().any(|known| known == word));
    let names_a_thing = names_a_short(&words) || words.iter().any(|word| !is_plain(word) && is_a_name(word));
    let has_a_strange_word = words.iter().any(|word| !is_plain(word) && !is_a_name(word));
    if !names_a_thing && words.len() <= 8 {
        // The judge takes "too fast" for a wish to be faster now and then, and the words say it plainly.
        let plain = format!(" {} ", words.join(" "));
        let any = |ways: &[&str]| ways.iter().any(|way| plain.contains(way));
        if any(&[" half as fast ", " as slow ", " half the speed ", " slower ", " slow it down ", " slow down ", " too fast ", " longer wait ", " more delay ", " longer delay "]) {
            return Some((Act::Slower, 1.0));
        }
        if any(&[" as fast ", " double the speed ", " faster ", " quicker ", " speed it up ", " speed up ", " too slow ", " shorter wait ", " less delay ", " shorter delay "]) && !has("which is") {
            return Some((Act::Faster, 1.0));
        }
    }
    if let Some(act) = which_row(&words) {
        return Some((act, 1.0));
    }
    // "How do I initialize it", "set it up": that stands in its first lines.
    const SETS_IT_UP: &[&str] = &[
        " set it up ", " set this up ", " set that up ", " set them up ", " set up it ", " set up this ", " setup it ", " setup this ",
        " initialize it ", " initialize this ", " initialize them ", " initialise it ", " init it ", " configure it ", " configure this ",
    ];
    let in_a_row = format!(" {} ", words.join(" "));
    if words.len() <= 8 && SETS_IT_UP.iter().any(|way| in_a_row.contains(way)) {
        return Some((Act::HowToUse, 0.95));
    }
    if !names_a_thing && !has_a_strange_word {
        if let Some(act) = by_its_words(&words) {
            return Some((act, 0.95));
        }
    }
    // "It always says 0", "it shows nan": a part that gives nothing.
    let gives = |list: &[&str]| words.iter().any(|word| list.contains(&word.as_str()));
    let is_of_it = gives(&["it", "always", "only", "still"]) && gives(&["says", "shows", "reads", "gives", "prints", "returns", "is", "stays"]);
    if is_of_it && words.len() <= 6 && gives(&["0", "zero", "nan", "1", "999", "255", "none", "null", "blank", "empty", "garbage"]) && !gives(&["max", "4095", "1023"]) {
        return Some((Act::NotWorking, 0.9));
    }
    let judge = sense::goes_on()?;
    let (encoder, _) = sense_ready()?;
    let chances = judge.chances(&encoder.embed(said));
    let (none, of_acts) = chances.split_last()?;
    let (at, chance) = of_acts.iter().copied().enumerate().max_by(|one, other| one.1.total_cmp(&other.1))?;
    let bar = if names_a_thing {
        WITH_A_NAME
    } else if has_a_strange_word {
        WITH_A_STRANGE_WORD
    } else if said != read {
        IN_ANOTHER_LANGUAGE
    } else {
        PLAINLY
    };
    let is_one = chance >= bar && (chance > *none || (!names_a_thing && !has_a_strange_word && chance > 0.5 * none));
    // "Without delay" is no wish to be faster, and "can I use two" does not choose the second: plain words that say so were
    // read above.
    let is_told_by_words = matches!(judge.names[at].as_str(), "faster" | "slower" | "first" | "second" | "third");
    let is_one = is_one && (has_a_strange_word || !is_told_by_words);
    // "What can you help me with" comes near to "I have another question".
    let is_one = is_one && !(judge.names[at] == "new-topic" && chance < 0.5);
    // "Add one more" is no wish for another example.
    let adds = has("add") && matches!(judge.names[at].as_str(), "example" | "code" | "more");
    let name = judge.names.get(at).filter(|_| is_one && !adds)?;
    NAMES.iter().find(|(known, _)| known == name).map(|(_, act)| (*act, chance))
}

/// A few wishes that the judge mixes up with others, and that a word or two of them give away. All the words are plain.
fn by_its_words(words: &[String]) -> Option<Act> {
    let has = |list: &str| words.iter().any(|word| list.split_ascii_whitespace().any(|known| known == word));
    let plain = format!(" {} ", words.join(" "));
    let any = |ways: &[&str]| ways.iter().any(|way| plain.contains(way));
    let begins = |list: &str| words.first().is_some_and(|first| list.split_ascii_whitespace().any(|known| known == first));
    if words.len() > 10 {
        return None;
    }
    if any(&[" are you sure ", " you sure ", " is that true ", " is that right ", " is that correct ", " is this correct ", " is this true "]) || plain == " really " {
        return Some(Act::Sure);
    }
    if any(&[" for nothing "]) {
        return Some(Act::Wrong);
    }
    let asks_for_the_pin = any(&[" where is the pin ", " which pin is it ", " what pin is it ", " where is its pin ", " where are the pins "]);
    // "Is it connected to the right pin", "did I wire it right": the picture of the wires tells it.
    let wired_right = has("connected wired wire connect plugged") && has("right correct correctly rightly wrong backwards reversed") && begins("is are did have do am");
    if asks_for_the_pin || wired_right && !has("still not") {
        return Some(Act::Wires);
    }
    if any(&[" what can i build ", " what can i make ", " what can we build ", " what can we make ", " what can i do with ", " what can you build ", " what can you make "]) {
        return Some(Act::Build);
    }
    // "Is it hard", "will this be hard for a beginner like me". "Something easier" is another wish.
    if has("hard difficult complicated easy") && begins("is are was will would how") && !has("make example way") {
        return Some(Act::Hard);
    }
    if has("where") && has("buy get find") && has("it one this them these those") && !has("error problem code mistake") && words.len() <= 7 && has("buy get") {
        return Some(Act::Buy);
    }
    // "Could you give me five more", "add more details to your answer", "that was short".
    let counts = has("five two three ten few some 2 3 4 5 10") && has("give provide show tell need want");
    let is_more = has("more") && !has("than time less faster slower one") && (counts || has("detail details detailed"));
    if is_more || any(&[" was short ", " too short ", " so short "]) || words.len() <= 3 && has("more") && has("2 3 4 5 five three two") {
        return Some(Act::More);
    }
    if words.len() <= 5 && has("others other") && has("any are there what") && !has("way ways word words pin pins") {
        return Some(Act::AnotherWay);
    }
    None
}

/// "The second one please", "number 2", "option 3".
fn which_row(words: &[String]) -> Option<Act> {
    const BESIDE: &str = "the one please number option row answer i mean yes that a";
    let said = |word: &String| match word.as_str() {
        "first" | "1" | "1st" | "top" => Some(Act::First),
        "second" | "2" | "2nd" | "middle" => Some(Act::Second),
        "third" | "3" | "3rd" | "last" | "bottom" => Some(Act::Third),
        _ => None,
    };
    // "Number one" and "two": the figure is written out.
    let after_number = words.windows(2).find(|pair| matches!(pair[0].as_str(), "number" | "option")).and_then(|pair| match pair[1].as_str() {
        "one" => Some(Act::First),
        "two" => Some(Act::Second),
        "three" => Some(Act::Third),
        _ => None,
    });
    let found: Vec<Act> = words.iter().filter_map(said).chain(after_number).collect();
    let says_no_more = words.iter().all(|word| said(word).is_some() || BESIDE.split_ascii_whitespace().any(|known| known == word) || matches!(word.as_str(), "two" | "three"));
    match found.as_slice() {
        [one] if says_no_more && words.len() <= 6 => Some(*one),
        _ => None,
    }
}

/// How the second of two questions reads, for the study in which the bars were set (`liyab-check go-on`).
pub fn how_it_goes_on(first: &str, then: &str, cx: &Context<'_>) -> serde_json::Value {
    let previous = ask_next(first, *cx, None);
    let said = small_talk::without_manners(then);
    let read = taglish::in_english(&said);
    let chances: Vec<(String, f32)> = match (sense::goes_on(), sense_ready()) {
        (Some(judge), Some((encoder, _))) => {
            let chances = judge.chances(&encoder.embed(&said));
            let names = judge.names.iter().cloned().chain(std::iter::once("none".to_string()));
            let mut named: Vec<(String, f32)> = names.zip(chances).collect();
            named.sort_by(|one, other| other.1.total_cmp(&one.1));
            named.truncate(3);
            named
        }
        _ => Vec::new(),
    };
    let seen = readings(&read, ByItself::of(&read, cx, previous.spoken_of()), cx, previous.spoken_of());
    let answer = ask_next(then, *cx, Some(&previous));
    serde_json::json!({
        "first": first, "then": then, "read": read, "subject": subject_of(previous.spoken_of()),
        "previous": previous.title, "wishes": chances, "act": act_of(&said, &read).map(|(act, _)| format!("{act:?}")),
        "telling": telling(&read), "points": seen.alone.points, "piece": seen.alone.is_a_piece,
        "alone": seen.alone.note, "alone_by_rule": seen.alone.is_by_rule, "alone_sure": seen.alone.sure, "alone_title": seen.alone.answer.title,
        "whole": (seen.whole.0.title.clone(), seen.whole.1),
        "usual": next::guess(&read, Some(previous.spoken_of())), "usual_alone": next::guess(&read, None),
        "with_subject": seen.with_subject.first().map(|(note, helps)| (note.title.clone(), *helps)), "the_same": seen.the_same,
        "title": answer.title, "text": answer.text, "also": answer.also, "code": answer.more, "voice": answer.voice,
        "related": answer.related.iter().map(|(title, _)| title.clone()).collect::<Vec<_>>(), "guess": answer.guess,
        "lesson": answer.lesson, "goes_on_from": answer.goes_on_from, "practice": answer.practice.is_some(), "wires": answer.wires.len(),
    })
}

/// "Say that again", "repeat what you just said".
fn says_again(question: &str) -> bool {
    let words = said_words(question);
    let has = |word: &str| words.iter().any(|said| said == word);
    // "How do I repeat a lesson", "repeat the step": the window has a button for each.
    if has("how") || has("lesson") || has("step") || has("loop") {
        return false;
    }
    words.len() <= 6 && words.iter().all(|word| is_plain(word) || word == "repeat") && (has("repeat") || has("again") && (has("say") || has("tell") || words.len() <= 2))
}

/// "The second one": the question behind that row of the last answer.
fn row_of(act: Act, last: &Answer) -> Option<String> {
    let at = match act {
        Act::First => 0,
        Act::Second => 1,
        Act::Third => 2,
        _ => return None,
    };
    last.related.get(at).or(last.related.last().filter(|_| at == 2)).map(|(_, question)| question.clone())
}

/// Other notes for the question that was read wrong, the best first.
fn second_guesses(about: &Answer, cx: &Context<'_>) -> Vec<(String, String)> {
    if about.asked.is_empty() {
        return Vec::new();
    }
    decide::weighed(&Asked::of(&about.asked, cx.board))
        .iter()
        .filter(|one| !about.told.contains(&one.note.id.as_str()) && one.note.title != about.title)
        .take(3)
        .map(|one| (one.note.title.clone(), one.note.title.clone()))
        .collect()
}

impl Act {
    /// The answer to a wish about what was said last. Nothing where there is none, and the question is read on.
    fn of(self, about: &Answer, question: &str, cx: &Context<'_>) -> Option<Answer> {
        match self {
            Act::NotWorking | Act::HowToUse | Act::AnotherWay if is_of_an_error(about) => in_what_was_said(about, question),
            Act::More => more(about),
            Act::Simpler => simpler(about),
            Act::Shorter => shorter(about),
            Act::Example => example(about, question),
            Act::Code => whole_code(about, cx),
            Act::ExplainCode => explained(about, question),
            Act::HowToUse => how_to_use(about),
            Act::AnotherWay => other_ways(about, cx),
            Act::NotWorking if cx.help.is_none() => not_working(about, question, cx),
            Act::Wires => its_wires(about, cx),
            Act::Parts => its_parts(about),
            Act::Lesson => its_lesson(about, cx),
            Act::OtherPin => another_pin(about, question, cx),
            Act::Faster => retimed(about, question, true, cx),
            Act::Slower => retimed(about, question, false, cx),
            Act::WillItWork => built_for_it(about, question),
            Act::NewTopic => small_talk::reply("i have another question", None),
            Act::Good => small_talk::reply("good", None),
            // Why a program does what it does stands in its lines.
            Act::Why if is_a_program(about) => explained(about, question),
            Act::Meaning if !about.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/code-")) => simpler(about),
            Act::WhichBetter if !compares(about) => Some(Answer {
                related: as_rows(&beside_it(about)),
                ..begun(about.title.clone(), "which-two").in_the_manner(Manner::Choose)
            }),
            Act::Cost => answers::find("project-cost").map(note_answer),
            Act::Buy => answers::find("where-to-buy").map(note_answer),
            Act::Build => projects::ideas_with(&next::names_of(about)),
            Act::Sure => {
                let mut answer = answers::find("when-i-am-wrong").map(note_answer)?;
                let others = second_guesses(about, cx);
                if !others.is_empty() {
                    answer.related = others;
                }
                Some(answer)
            }
            Act::Hard => match lesson_of(about) {
                Some(lesson) => Some(Answer { lesson: Some(lesson), ..begun(about.title.clone(), "go-further").in_the_manner(Manner::Tool) }),
                None => simpler(about),
            },
            Act::Wrong => {
                let mut answer = small_talk::reply("that is wrong", None)?;
                answer.related = second_guesses(about, cx);
                Some(answer)
            }
            _ => None,
        }
    }
}

/// The lines of a program that were shown last, and whether they are whole. The card of a library has its sample.
fn lines_of(about: &Answer) -> Option<(String, bool)> {
    let of_the_card = about.kit.filter(|_| about.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/kit-")));
    if let Some(library) = of_the_card.and_then(|index| KIT_LIBRARIES.get(index)) {
        return Some((library.sample.trim_matches('\n').to_string(), true));
    }
    let is_a_program = about.put || about.practice.is_some() || goes_on::note_of(about).is_some_and(|note| !note.more.is_empty() && note.more == about.more);
    (is_a_program && !about.more.trim().is_empty()).then(|| (about.more.clone(), about.put || about.practice.is_some()))
}

/// Whether what was said is a program she put together, so that more of it is what its lines do.
fn is_a_program(about: &Answer) -> bool {
    // The same program with other waits or on another pin is still one.
    let is_of_one = |voice: &str| ["ask/wish-", "ask/coach-"].iter().any(|begins| voice.starts_with(begins)) || matches!(voice, "ask/slower-now" | "ask/faster-now" | "ask/another-pin");
    about.practice.is_some() && about.voice.as_deref().is_some_and(is_of_one)
}

/// The notes beside what was said, without those that were said already.
fn beside_it(about: &Answer) -> Vec<&'static Note> {
    let mut found: Vec<&'static Note> = Vec::new();
    let behind_it = goes_on::note_of(about);
    let of_the_note = behind_it.into_iter().flat_map(|note| note.see.iter().filter_map(|id| answers::find(id)));
    let of_the_rows = about.related.iter().filter_map(|(title, _)| answers::all().iter().find(|note| note.title == *title));
    for note in behind_it.into_iter().chain(of_the_rows).chain(of_the_note) {
        let is_new = !about.told.contains(&note.id.as_str()) && note.title != about.title;
        if is_new && !found.iter().any(|other| other.id == note.id) {
            found.push(note);
        }
    }
    found
}

fn as_rows(notes: &[&'static Note]) -> Vec<(String, String)> {
    notes.iter().take(3).map(|note| (note.title.clone(), note.title.clone())).collect()
}

/// "Tell me more": what its lines do, or the next note beside it, or its lesson.
fn more(about: &Answer) -> Option<Answer> {
    if is_a_program(about) {
        return explained(about, "");
    }
    let beside = beside_it(about);
    if let Some(next) = beside.first() {
        let mut answer = note_answer(next);
        answer.lesson = answer.lesson.or(about.lesson);
        return Some(answer);
    }
    about.lesson.map(|lesson| Answer { lesson: Some(lesson), ..begun(about.title.clone(), "go-further").in_the_manner(Manner::Tool) })
}

/// The things a text names that have a note or a word of their own, in the order they stand in it.
fn words_to_ask_about(text: &str, about: &Answer) -> Vec<(String, String)> {
    static KNOWN: OnceLock<Vec<(Vec<String>, String, String)>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| {
        let mut known: Vec<(Vec<String>, String, String)> = Vec::new();
        for note in answers::all() {
            for way in note.ask.split('|').chain(note.points.iter().map(String::as_str)) {
                let way = way.trim().trim_end_matches('?').to_lowercase();
                let Some(name) = ["what is an ", "what is a ", "what is ", "what are "].iter().find_map(|begins| way.strip_prefix(begins)) else {
                    continue;
                };
                let words = words_of(name);
                if (1..=2).contains(&words.len()) && words.iter().any(|word| !is_plain(word)) {
                    known.push((words, note.title.clone(), note.title.clone()));
                }
            }
        }
        for (names, _, _) in terms::table() {
            let name = names.split('|').next().unwrap_or(names);
            known.push((words_of(name), name.to_string(), format!("what is {name}")));
        }
        // Words everybody meets on the first day, and a word with another meaning in most sentences.
        const NO_NEWS: &[&str] = &["liyab", "rust", "microcontroller", "board", "sketch", "program", "chip", "power", "computer", "lesson"];
        known.retain(|(name, _, _)| !matches!(name.as_slice(), [one] if NO_NEWS.contains(&one.as_str())));
        known
    });
    let words = words_of(text);
    let of_the_question = telling(&about.asked);
    let mut found: Vec<(usize, &str, &str)> = Vec::new();
    for (name, title, question) in known {
        let is_the_thing_itself = name.iter().all(|word| of_the_question.contains(word)) || *title == about.title;
        let same = |said: &String, word: &String| said == word || said.strip_suffix('s') == Some(word.as_str());
        let place = words.windows(name.len()).position(|window| window.iter().zip(name).all(|(said, word)| same(said, word)));
        if let Some(place) = place.filter(|_| !is_the_thing_itself) {
            if !found.iter().any(|(_, other, _)| other == title) {
                found.push((place, title, question));
            }
        }
    }
    found.sort_by_key(|(place, _, _)| *place);
    found.into_iter().take(3).map(|(_, title, question)| (title.to_string(), question.to_string())).collect()
}

/// The lesson that teaches what was said: its own, or that of the part it is about.
fn lesson_of(about: &Answer) -> Option<&'static str> {
    about
        .lesson
        .or_else(|| goes_on::note_of(about).and_then(|note| note.lesson.as_deref()))
        .or_else(|| part_of(about).and_then(|part| part.lesson.as_deref()))
}

/// "I don't get it": which word stops you? And the lesson, which goes one step at a time.
fn simpler(about: &Answer) -> Option<Answer> {
    let rows = words_to_ask_about(&about.text, about);
    // One word alone is no choice.
    if rows.len() < 2 {
        let lesson = lesson_of(about)?;
        return Some(Answer { lesson: Some(lesson), ..begun(about.title.clone(), "go-further").in_the_manner(Manner::Tool) });
    }
    let lesson = lesson_of(about);
    let name = if lesson.is_some() { "plainer-with-lesson" } else { "plainer" };
    Some(Answer { lesson, related: rows, ..begun(about.title.clone(), name).in_the_manner(Manner::Care) })
}

/// The first sentence of what was said. "Yes." and "It depends." take the next one along.
fn in_short(text: &str) -> String {
    let mut from = 0;
    for (at, _) in text.match_indices(['.', '!', '?']) {
        let ends = text[at + 1..].starts_with(' ') || at + 1 == text.len();
        if ends && at + 1 - from >= 32 {
            return text[..at + 1].to_string();
        }
        if ends {
            from = 0;
        }
    }
    text.to_string()
}

/// "Too long": one sentence of it, and the lines.
fn shorter(about: &Answer) -> Option<Answer> {
    if about.found_nothing() {
        return None;
    }
    let mut answer = begun(about.title.clone(), "in-short").in_the_manner(Manner::Idea);
    answer.also = match about.rows.first() {
        Some(row) => format!("{}: {}.", row.name, row.value.trim_end_matches('.')),
        None => in_short(&about.text),
    };
    if let Some((lines, whole)) = lines_of(about).filter(|(lines, _)| lines.lines().count() <= 8) {
        answer.more = lines;
        answer.put = whole;
    }
    Some(answer)
}

/// Lines that use it, and other ones where these were seen.
fn example(about: &Answer, question: &str) -> Option<Answer> {
    let wants_another = said_words(question).iter().any(|word| matches!(word.as_str(), "another" | "other" | "more" | "different" | "second"));
    let was_shown = lines_of(about).is_some();
    let with_lines = |note: &Note| Answer {
        more: note.more.clone(),
        put: note.put,
        lesson: note.lesson.as_deref().and_then(|id| lessons::find(id)).map(|lesson| lesson.id.as_str()),
        ..begun(note.title.clone(), "its-lines").in_the_manner(Manner::Code)
    };
    if wants_another && was_shown {
        let other = beside_it(about).into_iter().find(|note| !note.more.is_empty());
        if let Some(other) = other {
            let mut answer = with_lines(other);
            answer.told.push(other.id.as_str());
            return Some(answer);
        }
    }
    if let Some((lines, whole)) = lines_of(about) {
        return Some(Answer { more: lines, put: whole, lesson: about.lesson, ..begun(about.title.clone(), "its-lines").in_the_manner(Manner::Code) });
    }
    let other = beside_it(about).into_iter().find(|note| !note.more.is_empty())?;
    let mut answer = with_lines(other);
    answer.told.push(other.id.as_str());
    Some(answer)
}

/// Lines of a note that build inside `main` as they stand, and ask for something again and again: `was_pressed` once is
/// never. They get the loop that was taken for granted.
fn alone_in_a_loop(about: &Answer, lines: &str) -> Option<String> {
    let note = goes_on::note_of(about).filter(|note| note.more == about.more)?;
    let builds = crate::note_lines::all().iter().any(|around| around.note == note.id && around.stand_alone());
    let has_a_loop = lines.lines().any(|line| line.trim_start().starts_with("loop"));
    let asks_again = ["was_pressed()", "is_pressed()", "is_due()", "heard()"].iter().any(|word| lines.contains(word));
    if !builds || has_a_loop || !asks_again || lines.contains("let mut ") {
        return None;
    }
    let inside: Vec<String> = lines.lines().map(|line| if line.is_empty() { String::new() } else { format!("    {line}") }).collect();
    Some(format!("loop {{\n{}\n    wait_ms(5);\n}}", inside.join("\n")))
}

/// Whether what was spoken of sets two things side by side.
fn compares(about: &Answer) -> bool {
    let words = said_words(&format!("{} {}", about.asked, about.title));
    words.iter().any(|word| matches!(word.as_str(), "or" | "vs" | "versus" | "between" | "difference" | "which" | "better" | "and"))
}

/// The names boards go by.
const BOARDS: &str = "pico w pi raspberry esp32 esp32c3 esp32s3 esp32s2 esp32c6 s3 s2 c3 c6 arduino uno nano mega stm32 bluepill blackpill blue black pill rp2040 \
    zero esp8266 nodemcu wemos attiny85 attiny atmega microbit nrf52 super mini supermini devkit teensy pic 2";

/// "Does it have Wi-Fi", "how much memory has it", after a word on a board that was named: the table of the chips says it of that board.
fn of_the_same_board(about: &Answer, question: &str, cx: &Context<'_>) -> Option<Answer> {
    const OF_A_BOARD: [&str; 5] = ["chip-facts", "board-standing", "board-and-chip", "parts-of-a-board", "which-chip"];
    let was_a_board = about.voice.as_deref().and_then(|voice| voice.strip_prefix("ask/")).is_some_and(|voice| OF_A_BOARD.contains(&voice));
    let chosen = boards::find(cx.board.id)?;
    let (named, loosely, _) = facts::boards_in(&about.asked, chosen);
    let points = said_words(question).iter().any(|word| POINTING.split_ascii_whitespace().any(|known| known == word));
    let [board] = named.as_slice() else { return None };
    if !was_a_board || loosely || !points || !facts::boards_in(question, chosen).0.is_empty() {
        return None;
    }
    let whole = with_the_subject(question, &facts::called(board).to_lowercase());
    let mut answer = facts::answer(&whole, cx.board).or_else(|| boards_asked::answer(&whole, cx.board))?;
    answer.asked = whole;
    Some(answer)
}

/// "How do I connect the first one", after two things that stood side by side: the name in the place of its number.
fn of_one_of_two(about: &Answer, question: &str, cx: &Context<'_>) -> Option<Answer> {
    if about.voice.as_deref() != Some("ask/side-by-side") {
        return None;
    }
    let names: Vec<&str> = about.rows.iter().step_by(2).map(|row| row.name.as_str()).collect();
    let words: Vec<&str> = question.split_whitespace().collect();
    let plain = |word: &str| word.trim_matches(|letter: char| !letter.is_alphanumeric()).to_lowercase();
    let (at, name) = words.iter().enumerate().find_map(|(at, word)| {
        let place = match plain(word).as_str() {
            "first" | "former" => 0,
            "second" | "latter" => 1,
            "third" => 2,
            _ => return None,
        };
        Some((at, *names.get(place)?))
    })?;
    let from = if at > 0 && plain(words[at - 1]) == "the" { at - 1 } else { at };
    let to = if words.get(at + 1).is_some_and(|word| plain(word) == "one") { at + 2 } else { at + 1 };
    let whole = [&words[..from], &[name], &words[to..]].concat().join(" ");
    let mut answer = answered(&whole, *cx, None);
    if answer.found_nothing() || answer.is_unsure() {
        return None;
    }
    answer.asked = whole;
    Some(answer)
}

/// "Can I do that on the Pico": whether that board does it, and which pins it has for it.
fn on_another_board(about: &Answer, question: &str, cx: &Context<'_>) -> Option<Answer> {
    let is_a_board = |word: &String| BOARDS.split_ascii_whitespace().any(|known| known == word);
    let words = telling(question);
    // Which board to take is another question, and so is one about a board.
    let was_about_boards = telling(&about.asked).iter().any(is_a_board) || said_words(&about.asked).iter().any(|word| matches!(word.as_str(), "board" | "boards" | "buy"));
    let said = said_words(question);
    let has = |list: &str| said.iter().any(|word| list.split_ascii_whitespace().any(|known| known == word));
    let leans = has(POINTING) || has("about") || said.first().is_some_and(|word| matches!(word.as_str(), "and" | "on" | "but" | "or"));
    let sets_apart = has("between choose better best difference vs versus compare which");
    if words.is_empty() || !words.iter().all(is_a_board) || was_about_boards || !leans || sets_apart {
        return None;
    }
    let board = match pins::named_board(question, cx.board) {
        pins::Named::Known(board) if board.can_build() => board,
        pins::Named::Known(_) | pins::Named::Unknown => return standing::answer(&format!("can i use a {} with liyab", words.join(" ")), cx.board),
        pins::Named::Nothing => return None,
    };
    let spoken = format!("{} {} {}", about.asked, about.title, about.more).to_lowercase();
    let goes_through_the_air = ["wifi", "wi-fi", "bluetooth", "esp-now", "mqtt", "websocket", "web page", "http", "internet"].iter().any(|word| spoken.contains(word));
    let has_a_radio = matches!(board.family, crate::boards::Family::EspRiscv | crate::boards::Family::EspXtensa);
    if goes_through_the_air && !has_a_radio {
        return Some(begun(board.name, "no-radio-there").in_the_manner(Manner::Radio));
    }
    let lines = lines_of(about);
    let shown = lines.as_ref().map_or("", |(lines, _)| lines.as_str());
    let named = |name: &str| shown.split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_')).any(|word| word == name);
    let pins: Vec<String> = board.wires().map_or(Vec::new(), |wires| wires.list().iter().filter(|(name, _)| named(name)).map(|(name, pin)| format!("{name} is {pin}")).collect());
    let also = if pins.is_empty() { String::new() } else { format!("On the {}, {}.", board.name, pins.join(", ")) };
    let (more, put) = lines.unwrap_or_default();
    Some(Answer { also, more, put, ..begun(board.name, "also-there").in_the_manner(Manner::Chip) })
}

/// "Give me the full code": all of it in one sketch, ready for a tab of its own.
fn whole_code(about: &Answer, cx: &Context<'_>) -> Option<Answer> {
    let of_a_note_beside = || {
        let note = beside_it(about).into_iter().find(|note| note.put)?;
        Some((note.more.clone(), true, note.title.clone()))
    };
    let (lines, whole, title) = match lines_of(about) {
        Some((lines, true)) => (lines, true, about.title.clone()),
        Some((lines, false)) if alone_in_a_loop(about, &lines).is_some() => (lines, false, about.title.clone()),
        Some((lines, false)) => of_a_note_beside().unwrap_or((lines, false, about.title.clone())),
        None => of_a_note_beside()?,
    };
    let (lines, whole) = match alone_in_a_loop(about, &lines).filter(|_| !whole) {
        Some(in_a_loop) => (in_a_loop, true),
        None => (lines, whole),
    };
    let practice = about.practice.clone().filter(|_| lines == about.more).or_else(|| if whole { coach::whole_sketch(&lines, cx.board, false) } else { None });
    let name = if practice.is_some() { "whole-sketch" } else { "its-lines" };
    // What each line does was asked for by itself, and would stand above the whole of it.
    let was_told_by_lines = about.voice.as_deref().is_some_and(|voice| matches!(voice, "ask/line-by-line" | "ask/one-line"));
    Some(Answer {
        more: lines,
        put: whole,
        practice,
        wires: about.wires.clone(),
        also: if about.practice.is_some() && !was_told_by_lines { about.also.clone() } else { String::new() },
        lesson: about.lesson,
        ..begun(title, name).in_the_manner(Manner::Code)
    })
}

/// The line a question asks about: "the second line", "line 3", "the last line". Counted from one, and the last is nought.
fn which_line(question: &str) -> Option<usize> {
    let words = said_words(question);
    if !words.iter().any(|word| word == "line") {
        return None;
    }
    words.iter().find_map(|word| match word.as_str() {
        "first" | "top" => Some(1),
        "second" => Some(2),
        "third" => Some(3),
        "fourth" => Some(4),
        "fifth" => Some(5),
        "last" | "bottom" => Some(0),
        _ => word.parse().ok().filter(|number| (1..40).contains(number)),
    })
}

/// What each line of the program does, or the one that is asked about.
fn explained(about: &Answer, question: &str) -> Option<Answer> {
    const MOST: usize = 10;
    let (lines, whole) = lines_of(about)?;
    let told = line_by_line::told(&lines)?;
    let one = which_line(question).and_then(|number| match number {
        0 => told.last(),
        number => told.iter().find(|one| one.number == number).or_else(|| told.iter().rev().find(|one| one.number < number)),
    });
    let (name, also) = match one {
        Some(one) => ("one-line", one.words.clone()),
        None => ("line-by-line", told.iter().take(MOST).map(|one| one.words.as_str()).collect::<Vec<_>>().join("\n")),
    };
    Some(Answer {
        also,
        more: lines,
        put: whole,
        practice: about.practice.clone(),
        lesson: about.lesson,
        related: about.related.clone(),
        ..begun(about.title.clone(), name).in_the_manner(Manner::Code)
    })
}

/// "How do I use it": its lines, where it has some.
fn how_to_use(about: &Answer) -> Option<Answer> {
    let note = goes_on::note_of(about);
    // A thing to be made is already on the table. A thing that was explained has a recipe beside it.
    let beside = || beside_it(about).into_iter().find(|note| note.put);
    if let Some((lines, true)) = lines_of(about) {
        return Some(Answer { more: lines, put: true, lesson: about.lesson, ..begun(about.title.clone(), "its-lines").in_the_manner(Manner::Code) });
    }
    if let Some(recipe) = note.and_then(|_| beside()) {
        return Some(note_answer(recipe));
    }
    None
}

/// "Is there another way": what stands beside it.
fn other_ways(about: &Answer, cx: &Context<'_>) -> Option<Answer> {
    let mut beside = beside_it(about);
    if beside.is_empty() {
        let near = decide::weighed(&Asked::of(&about.asked, cx.board));
        beside = near.iter().filter(|one| !about.told.contains(&one.note.id.as_str()) && one.helps >= 0.1).map(|one| one.note).collect();
    }
    (!beside.is_empty()).then(|| Answer { related: as_rows(&beside), ..begun(about.title.clone(), "other-ways").in_the_manner(Manner::Choose) })
}

/// "It does not work": what goes wrong with this very thing, and else what to tell her.
fn not_working(about: &Answer, question: &str, cx: &Context<'_>) -> Option<Answer> {
    let subject = subject_of(about);
    // A part that is read and gives nothing, or always the same.
    let is_read = [".read()", ".distance", "Some("].iter().any(|word| about.more.contains(word));
    let tells_of_a_value = said_words(question).iter().any(|word| matches!(word.as_str(), "0" | "zero" | "nan" | "none" | "null" | "999" | "255" | "empty" | "blank"));
    if is_read && tells_of_a_value && !about.told.contains(&"sensor-nothing") {
        if let Some(note) = answers::find("sensor-nothing") {
            return Some(note_answer(note));
        }
    }
    if !subject.is_empty() {
        let trouble = format!("my {subject} does not work");
        let found = decide::weighed(&Asked::of(&trouble, cx.board));
        let fits = |one: &&Weighed| one.note.manner == Manner::Fix && one.helps >= 0.4 && !about.told.contains(&one.note.id.as_str());
        if let Some(one) = found.iter().take(3).find(fits) {
            return Some(note_answer(one.note));
        }
    }
    Some(answered("it does not work", *cx, None))
}

/// The part that was spoken of: the one the question names, or the one of the library.
fn part_of(about: &Answer) -> Option<&'static wires::Part> {
    let named = wires::parts().named_in(&wires::plain(&about.asked)).map(|(part, ..)| part.name.clone());
    let of_the_library = || {
        let library = KIT_LIBRARIES.get(about.kit?)?;
        wires::parts().cards.iter().find(|card| card.is_of_the_library(library.word)).map(|card| card.name.clone())
    };
    let name = named.or_else(of_the_library)?;
    wires::parts().find(&name)
}

/// "Can you draw the circuit": the wires of what was just said.
fn its_wires(about: &Answer, cx: &Context<'_>) -> Option<Answer> {
    if !about.wires.is_empty() {
        return Some(Answer {
            wires: about.wires.clone(),
            pins: about.pins.clone(),
            show_board: about.show_board,
            ..begun(about.title.clone(), "its-wires").in_the_manner(Manner::Wire)
        });
    }
    if let Some(part) = part_of(about) {
        return Some(wires::shown(part, "", cx.board));
    }
    let uses_the_board_alone = lines_of(about).is_some_and(|(lines, _)| {
        (lines.contains("board.led") || lines.contains("board.button")) && !lines.contains("PIN_") && !lines.contains("ANALOG") && !lines.contains("SDA")
    });
    uses_the_board_alone.then(|| begun(about.title.clone(), "no-wires").in_the_manner(Manner::Wire))
}

/// "What parts do I need": those of the program or of the project.
fn its_parts(about: &Answer) -> Option<Answer> {
    let mut parts: Vec<String> = Vec::new();
    let mut add = |name: String| {
        if !name.is_empty() && !parts.contains(&name) {
            parts.push(name);
        }
    };
    for (_, question) in &about.related {
        if let Some(name) = question.strip_prefix("how do I connect a ") {
            add(name.to_string());
        }
    }
    if let Some(part) = part_of(about) {
        add(part.name.clone());
    }
    let has_a_resistor = about.wires.iter().any(|wire| wire.carries != Carries::Nothing && format!("{} {}", wire.leg, wire.beside).contains("resistor"));
    let ohms = about.wires.iter().find_map(|wire| {
        let words: Vec<&str> = wire.leg.split(' ').chain(wire.beside.split(' ')).collect();
        words.windows(2).find(|pair| pair[1].starts_with("resistor")).map(|pair| pair[0].to_string())
    });
    if has_a_resistor {
        add(ohms.map_or("a resistor".to_string(), |ohms| format!("a {ohms} resistor")));
    }
    if parts.is_empty() {
        let uses_the_board_alone = lines_of(about).is_some_and(|(lines, _)| !lines.contains("PIN_") && !lines.contains("ANALOG") && !lines.contains("SDA"));
        return uses_the_board_alone.then(|| begun(about.title.clone(), "no-parts").in_the_manner(Manner::Wire));
    }
    let rows = about.related.iter().filter(|(_, question)| question.starts_with("how do I connect a ")).cloned().collect();
    Some(Answer {
        also: format!("{}.", parts.join(", ")),
        related: rows,
        wires: about.wires.clone(),
        ..begun(about.title.clone(), "its-parts").in_the_manner(Manner::Wire)
    })
}

/// "Is there a lesson about it".
fn its_lesson(about: &Answer, cx: &Context<'_>) -> Option<Answer> {
    if let Some(lesson) = lesson_of(about) {
        return Some(Answer { lesson: Some(lesson), ..begun(about.title.clone(), "go-further").in_the_manner(Manner::Tool) });
    }
    let asked = Asked::of(&about.asked, cx.board);
    let found = in_lessons::found(&asked, 0.0);
    let named = in_lessons::to_name(&found, true);
    if named.is_empty() {
        return Some(Answer { related: as_rows(&beside_it(about)), ..begun(about.title.clone(), "no-lesson").in_the_manner(Manner::Unknown) });
    }
    Some(Answer { lessons: named, ..begun("These lessons speak of it", "the-lessons").in_the_manner(Manner::Idea) })
}

/// "Can I use another pin": yes, and which ones are free.
fn another_pin(about: &Answer, question: &str, cx: &Context<'_>) -> Option<Answer> {
    if said_words(question).iter().any(|word| word.bytes().any(|byte| byte.is_ascii_digit())) {
        return None;
    }
    let (lines, _) = lines_of(about)?;
    let with_a_pin: Vec<&str> = lines.lines().filter(|line| ["PIN_", "ANALOG", ".pin(", ".output(", ".input("].iter().any(|name| line.contains(name))).collect();
    if with_a_pin.is_empty() {
        return None;
    }
    let free = pins::answer("which pins are safe to use", cx.board)?;
    Some(Answer {
        also: free.also,
        pins: free.pins,
        show_board: free.show_board,
        more: with_a_pin.join("\n"),
        ..begun(about.title.clone(), "another-pin").in_the_manner(Manner::Wire)
    })
}

/// How many times faster is wished for.
fn how_much(question: &str) -> f32 {
    let words = said_words(question);
    let has = |list: &[&str]| words.iter().any(|word| list.contains(&word.as_str()));
    let number = words.iter().find_map(|word| word.trim_end_matches('x').parse::<f32>().ok()).filter(|number| (1.1..=100.0).contains(number));
    if let Some(number) = number {
        return number;
    }
    if has(&["three", "thrice"]) {
        3.0
    } else if has(&["ten"]) {
        10.0
    } else if has(&["bit", "little", "slightly"]) {
        1.5
    } else if has(&["much", "lot", "way"]) {
        4.0
    } else {
        2.0
    }
}

/// The same lines with their waits longer or shorter, and what changed first.
fn with_other_waits(lines: &str, times: f32, is_faster: bool) -> Option<(String, String)> {
    let mut made = String::with_capacity(lines.len());
    let mut change = None;
    let mut rest = lines;
    while let Some((at, name)) = ["wait_ms(", "Every::ms("].iter().filter_map(|name| Some((rest.find(name)?, *name))).min() {
        let from = at + name.len();
        let length = rest[from..].find(|letter: char| !(letter.is_ascii_digit() || letter == '_')).unwrap_or(rest.len() - from);
        made.push_str(&rest[..from]);
        let number: Option<u32> = rest[from..from + length].replace('_', "").parse().ok();
        // A wait of a few milliseconds is for the contacts of a button or for the bus, and not for the eye.
        match number.filter(|number| *number > 20) {
            Some(number) => {
                let exact = if is_faster { number as f32 / times } else { number as f32 * times };
                let step = if exact >= 100.0 { 10.0 } else { 1.0 };
                let new = ((exact / step).round() * step).max(1.0) as u32;
                made.push_str(&new.to_string());
                change.get_or_insert_with(|| format!("{number} is {new} now."));
            }
            None => made.push_str(&rest[from..from + length]),
        }
        rest = &rest[from + length..];
    }
    made.push_str(rest);
    change.map(|change| (made, change))
}

/// "Make it faster", of the lines that were shown last.
fn retimed(about: &Answer, question: &str, is_faster: bool, cx: &Context<'_>) -> Option<Answer> {
    let (lines, whole) = lines_of(about)?;
    let (made, change) = with_other_waits(&lines, how_much(question), is_faster)?;
    let practice = about.practice.as_ref().and_then(|_| coach::whole_sketch(&made, cx.board, false));
    Some(Answer {
        also: change,
        more: made,
        put: whole,
        practice,
        wires: about.wires.clone(),
        lesson: about.lesson,
        ..begun(about.title.clone(), if is_faster { "faster-now" } else { "slower-now" }).in_the_manner(Manner::Time)
    })
}

/// "Will it work on my board": the lines were built for it. What is asked about danger goes on to the notes.
fn built_for_it(about: &Answer, question: &str) -> Option<Answer> {
    let asks_of_danger = said_words(question).iter().any(|word| matches!(word.as_str(), "safe" | "break" | "breaks" | "burn" | "burns" | "dangerous"));
    let (lines, whole) = lines_of(about).filter(|(_, whole)| *whole && !asks_of_danger)?;
    Some(Answer { more: lines, put: whole, ..begun(about.title.clone(), "built-for-it").in_the_manner(Manner::Idea) })
}

/// What was spoken of, in a word or a few.
fn subject_of(about: &Answer) -> String {
    let of_the_card = about.kit.filter(|_| about.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/kit-") || voice.starts_with("ask/word-")));
    if let Some(library) = of_the_card.and_then(|index| KIT_LIBRARIES.get(index)) {
        return library.name.to_lowercase();
    }
    // The newest thing that was named: a number was printed, and then it went onto the display.
    let is_a_deed = |word: &String| DOING.split_ascii_whitespace().any(|known| known == word);
    let named = |part: &str| -> Vec<String> {
        let words: Vec<String> = telling(part).into_iter().filter(|word| !word.bytes().all(|byte| byte.is_ascii_digit())).collect();
        let things: Vec<String> = words.iter().filter(|word| !is_a_deed(word)).take(4).cloned().collect();
        if things.is_empty() { words.into_iter().take(4).collect() } else { things }
    };
    let words = about.asked.split(", ").map(named).filter(|words| !words.is_empty()).last().unwrap_or_default();
    if words.is_empty() { telling(&about.title).into_iter().take(3).collect::<Vec<_>>().join(" ") } else { words.join(" ") }
}

/// Words a piece of a question begins with that goes on in the middle of a sentence.
const GOES_ON: &str = "and but or so then with without in on at for from to by every only after before until while if when about instead as like";
/// Words that point at something said before.
const POINTING: &str = "it its that thats this them they their those these both";
/// Of those, the ones that a name can stand in the place of.
const IN_PLACE_OF_A_NAME: &str = "it that this them they these those";
/// Words of doing. A question without one is a piece: "how much current", "bigger text".
const DOING: &str = "is are am was were be been do does did can could will would should shall may might must has have had need needs want wants use used \
    make makes made work works go goes get gets put show give take turn set read write run runs happen happens mean means cant dont doesnt wont isnt \
    explain tell buy find know see look start stop open close save send connect add remove change play blink print move keep keeps let try fix call \
    wire measure control upload verify learn build beep count";
/// Words a question begins with, as a wish does not.
const ASKING: &str = "can could is are was do does did what whats which who when where why how will would should may has have";

/// How a question reads by itself.
pub(super) struct ByItself {
    /// What is said to it with nothing said before.
    answer: Answer,
    /// Whether that says that nothing was found, or only where to look.
    is_weak: bool,
    /// The first note for it, and how surely that one helps.
    note: Option<(&'static str, f32)>,
    /// Whether a rule answers it: a sum, a table, a program.
    is_by_rule: bool,
    /// Whether that is the table of the subjects or that of the words of Rust.
    is_in_a_table: bool,
    /// How sure that answer is. What she would say she is sure of.
    sure: f32,
    /// How many words name something.
    telling: usize,
    /// Whether it points at something: "it", "that one".
    points: bool,
    /// Whether it is a piece of a sentence: it goes on in the middle, or nothing is done in it.
    is_a_piece: bool,
    /// Whether it is told and not asked.
    is_a_wish: bool,
    /// Whether it begins as the middle of a sentence does: "and at night", "in inches".
    goes_on_in_the_middle: bool,
    /// Whether only a look at the open sketch answers it: "how can I change the timing of this".
    is_of_the_sketch: bool,
    /// Whether a word of Arduino or C is looked up in it: "and micros", after millis.
    names_a_word: bool,
    /// Whether it asks what one thing is, by its name: "what is an actuator". That needs no question before it.
    is_one_thing: bool,
    /// Whether it asks for what every part has: "what is the accuracy", after a BME280. What the word means is told where nothing else is
    /// found.
    is_a_property: bool,
}

/// Whether a recording is that of a note about the window: how its text is made larger, where sketches are kept.
fn is_of_the_window(voice: Option<&str>) -> bool {
    let name = voice.and_then(|voice| voice.strip_prefix("ask/"));
    name.is_some_and(|name| sense::in_window().is_some_and(|subjects| subjects.names.iter().any(|known| known == name)))
}

/// Words that are said of the window. "How do I clear the screen", after a word on a display, has none of them.
const OF_THE_WINDOW: &str = "liyab lia ide app editor window tab tabs menu sketch sketches lesson lessons verify verifying upload uploading monitor \
    plotter port ports debug breakpoint file files folder theme font library libraries crate crates example examples mouse keyboard shortcut \
    undo redo install update voice sound code program project software installed installing teacher students class classroom step";

impl ByItself {
    fn of(question: &str, cx: &Context<'_>, about: &Answer) -> Self {
        let words = said_words(question);
        let is_in = |word: &str, list: &str| list.split_ascii_whitespace().any(|known| known == word);
        // What is done is no name of a thing.
        let telling = telling(question).iter().filter(|word| !is_in(word, DOING)).count();
        // "As vs try_into" begins with a word of Rust.
        let is_a_pair = words.iter().any(|word| is_in(word, "vs versus"));
        let goes_on_in_the_middle = words.first().is_some_and(|word| is_in(word, GOES_ON)) && telling <= 2 && !is_a_pair;
        // "RTIC vs Embassy" does nothing either, and is a question. "How to debug" names what is to be done.
        let asks_how_to = telling > 0 && words.len() > 2 && words[0] == "how" && words[1] == "to";
        let says_no_deed = words.len() <= 3 && !asks_how_to && !words.iter().any(|word| is_in(word, DOING) || is_in(word, "my or vs versus between difference"));
        let answer = answered(question, *cx, None);
        let note = decide::weighed(&Asked::of(question, cx.board)).first().map(|one| (one.note.id.as_str(), one.helps));
        // Round 26: "esp32 spi interface" and "rust struct example" name what they are about, and a table leads to the note.
        let is_in_a_table = subjects::answer(question, cx.board)
            .or_else(|| syntax::answer(question, cx.board))
            .or_else(|| beside::answer(question))
            .or_else(|| boards_asked::answer(question, cx.board))
            .is_some_and(|told| told.voice == answer.voice);
        let is_a_note = !is_in_a_table && answer.voice.as_deref().and_then(|voice| voice.strip_prefix("ask/")).is_some_and(|name| answers::find(name).is_some());
        // "A lesson speaks of that" is said where no note is sure.
        // "This wire is hot" points at what lies on the table, and not at what was spoken of.
        let is_on_the_table = telling > 0
            && words.windows(2).any(|pair| matches!(pair[0].as_str(), "this" | "that" | "these" | "those") && matches!(pair[1].as_str(), "wire" | "wires" | "cable" | "cables"));
        // "What is this software about" and "what do I do in this step" are asked of the window, whatever was spoken of. And "I know
        // that it worked" points with one word less.
        let is_said_of_the_window = is_of_the_window(answer.voice.as_deref()) && !is_of_the_window(about.voice.as_deref()) && words.iter().any(|word| is_in(word, OF_THE_WINDOW));
        // "I know that the upload worked" has a "that" which joins two halves and points at nothing.
        let joins = |at: usize| words[at] == "that" && at > 0 && at + 2 < words.len() && is_in(&words[at - 1], "know say says said so sure mean means true see think tell tells told notice");
        let points_at_it = !is_on_the_table && !is_said_of_the_window && words.iter().enumerate().any(|(at, word)| is_in(word, POINTING) && !joins(at));
        // "How do I clear it", after a word on a display, is not asked about the Serial tab.
        let is_a_stranger = is_of_the_window(answer.voice.as_deref())
            && !is_of_the_window(about.voice.as_deref())
            && !words.iter().any(|word| is_in(word, OF_THE_WINDOW))
            && points_at_it
            && note.is_none_or(|(_, helps)| helps < 0.93);
        // "What can you help me with" is asked of her, whatever was spoken of.
        let is_about_her = is_of_the_window(answer.voice.as_deref()) && !points_at_it && words.iter().any(|word| matches!(word.as_str(), "you" | "your" | "lia"));
        let is_a_property = answer.voice.as_deref() == Some("ask/in-short") && beside::is_a_property(question);
        let is_weak = answer.is_unsure() || is_a_stranger && !is_about_her || answer.voice.as_deref() == Some("ask/in-a-lesson") || is_a_property;
        let telling = if is_about_her || is_said_of_the_window { telling.max(1) } else { telling };
        let is_by_rule = !is_weak && !is_a_note;
        let of_the_note = note.map_or(0.0, |(_, helps)| helps);
        let sure = if is_by_rule {
            0.9
        } else if is_weak {
            of_the_note.min(0.77)
        } else {
            of_the_note.max(0.8)
        };
        Self {
            note,
            is_weak,
            is_by_rule,
            is_in_a_table,
            sure,
            telling,
            points: points_at_it,
            is_a_piece: goes_on_in_the_middle || says_no_deed && !is_in_a_table,
            goes_on_in_the_middle,
            is_a_wish: !words.first().is_some_and(|word| is_in(word, ASKING)),
            is_of_the_sketch: answer.voice.as_deref().is_some_and(|voice| matches!(voice, "ask/the-timing" | "ask/no-timing")),
            names_a_word: is_by_rule && answer.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/rust-")),
            is_one_thing: beside::asks_what_it_is(question) && answer.voice != about.voice,
            is_a_property,
            answer,
        }
    }

    /// How much less this reading counts beside one with the question before: plain words say nothing alone, and a piece little.
    fn handicap(&self) -> f32 {
        match (self.telling, self.points, self.is_a_piece) {
            (0, true, _) => 0.6,
            // "What if I have three" names nothing, and nothing was found for it.
            (0, false, false) if self.is_weak => 0.6,
            (0, false, false) => 0.1,
            (0, false, true) | (_, true, true) => 0.45,
            (_, false, true) => 0.4,
            // "How do I sort it" names what is to be done, and there is a note on just that.
            (_, true, false) if !self.is_weak && self.sure >= 0.9 => 0.05,
            (_, true, false) => 0.25,
            _ => 0.0,
        }
    }

    /// Whether it needs no question before it. "Show the temperature" may want it on the display that was spoken of.
    fn stands(&self) -> bool {
        let may_want_more = self.is_by_rule && !self.is_in_a_table && self.is_a_wish && self.telling <= 1;
        let is_whole = self.telling > 0 && self.handicap() == 0.0 && !may_want_more;
        (is_whole || self.is_one_thing) && !self.is_weak
    }
}

/// How a question reads behind the one before it.
pub(super) struct Readings {
    pub alone: ByItself,
    /// What both together are answered with, and how surely.
    pub whole: (Answer, f32),
    /// The notes for the question with what was spoken of in the place of "it", without what was said already.
    pub with_subject: Vec<(&'static Note, f32)>,
    /// How surely the note that was said last answers this as well.
    pub the_same: f32,
    /// Whether it asks for something one sentence can say: a number, a place, or what is done with a thing it names.
    pub may_be_in_there: bool,
    /// How near the nearest sentence of what was said last comes to it.
    pub near_in_there: f32,
}

/// The name of what was spoken of in the place of the first "it", or behind the question.
fn with_the_subject(question: &str, subject: &str) -> String {
    let bare = question.trim().trim_end_matches(['?', '.', '!']);
    let mut is_put = false;
    let words: Vec<String> = bare
        .split(' ')
        .map(|word| {
            let plain = word.trim_matches(|letter: char| !letter.is_alphanumeric()).to_lowercase();
            // "That" before another word points with it: "that pin" stays.
            if !is_put && IN_PLACE_OF_A_NAME.split_ascii_whitespace().any(|known| known == plain) {
                is_put = true;
                return format!("the {subject}");
            }
            word.to_string()
        })
        .collect();
    if is_put { words.join(" ") } else { format!("{bare} {subject}") }
}

/// How surely an answer is one. A table and a sum are exact. A program she put together fits a wish, and not a question that
/// begins with "can I". A note is as sure as the net and the judge are of it.
fn surety(answer: &Answer, question: &str, is_a_wish: bool, cx: &Context<'_>) -> f32 {
    // "A lesson speaks of that" is said where no note is sure.
    if answer.is_unsure() || answer.is_small_talk() || answer.voice.as_deref() == Some("ask/in-a-lesson") {
        return 0.0;
    }
    let recording = answer.voice.as_deref().and_then(|voice| voice.strip_prefix("ask/")).unwrap_or("");
    // Round 30: the card of a part and that of a project can open a sketch as well, and are as exact as any table.
    let is_a_card = ["wire-", "project-", "its-"].iter().any(|begins| recording.starts_with(begins));
    let is_put_together = answer.practice.is_some() && !is_a_card || recording.starts_with("wish-") || recording.starts_with("coach-");
    if is_put_together {
        if is_a_wish {
            return 0.95;
        }
        // "How do I add two", after a text: a program that the question before does not make by itself has both in it.
        let first = question.split(", ").next().unwrap_or(question);
        let is_of_the_first = wishes::with_practice(first, cx.board).is_some_and(|before| before.more == answer.more);
        let asks_how = said_words(question.rsplit(", ").next().unwrap_or(question)).starts_with(&["how".to_string()]);
        return if asks_how && !is_of_the_first { 0.8 } else { 0.45 };
    }
    match answers::find(recording) {
        Some(note) => decide::weighed(&Asked::of(question, cx.board)).iter().find(|one| one.note.id == note.id).map_or(0.7, |one| one.helps.max(0.5)),
        None => 0.95,
    }
}

/// Whether a question asks what a word means that does not stand in what was said: "what is a heartbeat", after a word on a
/// capacitor. "What is the range" asks for a value, and that may stand there in other words.
fn asks_for_a_new_word(question: &str, about: &Answer) -> bool {
    let words = said_words(question);
    let asks_what_it_is = match words.as_slice() {
        [what, is, ..] if what == "what" => is == "is" || is == "are",
        [what, ..] => what == "whats",
        [] => false,
    };
    let points = words.iter().any(|word| matches!(word.as_str(), "the" | "its" | "it" | "this" | "that" | "your" | "my"));
    let said = words_of(&format!("{} {} {} {}", about.asked, about.title, about.text, about.also));
    let is_said = |word: &String| said.iter().any(|known| known == word || known.strip_suffix('s') == Some(word.as_str()) || word.strip_suffix('s') == Some(known.as_str()));
    let named = telling(question);
    asks_what_it_is && !points && !named.is_empty() && !named.iter().any(is_said)
}

pub(super) fn readings(question: &str, alone: ByItself, cx: &Context<'_>, about: &Answer) -> Readings {
    // A program keeps every change that was wished for. What was explained goes back to the first question.
    let first = about.asked.split(", ").next().unwrap_or(&about.asked);
    let (one, other) = if is_a_program(about) { (about.asked.as_str(), first) } else { (first, about.asked.as_str()) };
    let mut whole_question = joined(one, question);
    let mut whole = answered(&whole_question, *cx, None);
    if one != other && whole.is_unsure() {
        whole_question = joined(other, question);
        whole = answered(&whole_question, *cx, None);
    }
    // "ESP32-C3 vs ESP32-S3, pinout of my board" has both boards in it still, and is answered as the question before was.
    let is_the_pair = whole.voice.as_deref() == Some("ask/side-by-side") && beside::answer(one).is_some_and(|before| before.title == whole.title);
    let is_the_same = is_the_pair || whole.title == about.title && whole.more == about.more && whole.rows.iter().map(|row| &row.value).eq(about.rows.iter().map(|row| &row.value));
    let sure = surety(&whole, &whole_question, alone.is_a_wish, cx);
    let subject = subject_of(about);
    let mut the_same = if is_the_same { sure } else { 0.0 };
    let with_subject: Vec<(&'static Note, f32)> = if subject.is_empty() {
        Vec::new()
    } else {
        let found = decide::weighed(&Asked::of(&with_the_subject(question, &subject), cx.board));
        let was_said = |one: &Weighed| about.told.contains(&one.note.id.as_str()) || one.note.title == about.title;
        the_same = found.iter().filter(|one| was_said(one)).map(|one| one.helps).fold(the_same, f32::max);
        found.into_iter().filter(|one| !was_said(one)).take(3).map(|one| (one.note, one.helps)).collect()
    };
    let asks_how_much = said_words(question).iter().any(|word| matches!(word.as_str(), "many" | "much" | "long" | "often" | "where" | "which" | "when"));
    // "How do I open it again": what is to be done is named, if not with what.
    let names_a_deed = said_words(question).iter().any(|word| {
        matches!(word.as_str(), "open" | "close" | "save" | "send" | "connect" | "add" | "remove" | "play" | "upload" | "count" | "measure" | "control" | "lend" | "stop" | "start" | "turn")
    });
    Readings {
        may_be_in_there: ((alone.telling > 0 || names_a_deed) && !alone.is_a_wish || asks_how_much) && !asks_for_a_new_word(question, about),
        alone,
        whole: (whole, if is_the_same { 0.0 } else { sure }),
        with_subject,
        the_same,
        near_in_there: nearest_sentence(&about.text, question, &with_the_subject(question, &subject)).map_or(0.0, |(_, both, near)| if near >= IN_ITS_OWN_WORDS { both } else { 0.0 }),
    }
}

/// Which reading is taken, and how sure it is.
enum Taken {
    Whole(f32),
    WithSubject(f32),
    /// It is in the note that was said last.
    TheSame,
    /// The question stands by itself.
    Alone,
    /// None is sure, and these notes come near.
    Unsure,
}

/// A note is never surer than what a table says or a program that was made for the whole wish.
const SURE_AS_A_NOTE_CAN_BE: f32 = 0.93;

fn taken(read: &Readings) -> Taken {
    let alone = &read.alone;
    let handicap = alone.handicap();
    // Two readings that find the same note are surer than each of them.
    let with_the_other = |id: &str, sure: f32| match alone.note {
        Some((note, helps)) if note == id && !alone.is_by_rule => (sure.max(helps) + 0.1).min(SURE_AS_A_NOTE_CAN_BE),
        _ => sure.min(SURE_AS_A_NOTE_CAN_BE),
    };
    let (answer, sure) = &read.whole;
    let whole_note = goes_on::note_of(answer).filter(|_| answer.practice.is_none());
    let whole = match whole_note {
        Some(note) if *sure > 0.0 => with_the_other(&note.id, *sure),
        _ => *sure,
    };
    let with_subject = read.with_subject.first().map_or(0.0, |(note, helps)| {
        let sure = with_the_other(&note.id, *helps);
        if whole_note.is_some_and(|other| other.id == note.id) { (sure.max(whole) + 0.05).min(SURE_AS_A_NOTE_CAN_BE) } else { sure }
    });
    let best = whole.max(with_subject);
    // A program that was made with both halves of the wish has more of it than one made with the last. And one that was made
    // with the last alone does not give way to a note.
    let is_a_program_of_both = whole > SURE_AS_A_NOTE_CAN_BE && whole_note.is_none();
    // "In inches" goes on in the middle of a sentence, and "do I need it for a button" asks about what was spoken of. A wish
    // that begins with "make it" has its own deed.
    let leans = (alone.goes_on_in_the_middle || alone.points && !alone.is_a_wish) && !alone.is_of_the_sketch && !alone.names_a_word;
    if alone.is_by_rule && !is_a_program_of_both && !leans {
        return Taken::Alone;
    }
    let ties = alone.is_by_rule && alone.telling <= 2;
    // What does not lean on anything goes on from the question before only where that is quite sure.
    let enough = if handicap == 0.0 {
        SURE_OF_ITSELF
    } else if alone.telling == 0 && !read.may_be_in_there {
        SURE_OF_PLAIN_WORDS
    } else {
        SURE
    };
    if best >= enough && (best + handicap > alone.sure || ties) && (best >= 0.75 || best >= read.the_same) {
        return if whole >= with_subject { Taken::Whole(whole) } else { Taken::WithSubject(with_subject) };
    }
    let is_in_there = read.may_be_in_there && (read.the_same >= 0.75 || read.the_same >= 0.4 && read.near_in_there >= NEAR_ENOUGH_ALONE);
    // "How do I get out of it" says nothing by itself, whatever is found for it.
    let says_nothing_alone = alone.telling == 0 && alone.points && !alone.is_by_rule && !(alone.is_a_wish && alone.sure >= 0.9);
    // "Is it wired wrong" has a note that is sure of it, and a sentence that only comes near is no answer to it.
    let is_surely_alone = alone.sure >= 0.9 && read.near_in_there < 0.5 && !alone.is_by_rule;
    if !alone.is_weak && !says_nothing_alone && !(is_in_there && alone.points && !is_surely_alone) {
        return Taken::Alone;
    }
    if is_in_there { Taken::TheSame } else { Taken::Unsure }
}

/// The sentence of a text that comes nearest to a question, and how near it is: to its own words, and to them with the name
/// of the thing. With the name alone, the sentence that says what the thing is would nearly always come first.
fn nearest_sentence(text: &str, question: &str, with_the_name: &str) -> Option<(String, f32, f32)> {
    let (encoder, _) = sense_ready()?;
    let asked = encoder.embed(question);
    let named = encoder.embed(with_the_name);
    let mut sentences = Vec::new();
    let mut from = 0;
    for (at, _) in text.match_indices(['.', '!', '?']) {
        if text[at + 1..].starts_with(' ') || at + 1 == text.len() {
            sentences.push(text[from..=at].trim());
            from = at + 1;
        }
    }
    // Whoever asks for a number wants the sentence that has one.
    let asks_for_a_number = said_words(question).windows(2).any(|pair| {
        pair[0] == "how" && matches!(pair[1].as_str(), "much" | "many" | "long" | "far" | "high" | "big" | "often" | "fast") || pair[0] == "what" && matches!(pair[1].as_str(), "value" | "size" | "number" | "voltage")
    });
    let has_a_number = |sentence: &str| {
        const NUMBERS: &[&str] = &["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "twenty", "fifty", "hundred", "thousand", "many", "some"];
        sentence.bytes().any(|byte| byte.is_ascii_digit()) || words_of(sentence).iter().any(|word| NUMBERS.contains(&word.as_str()))
    };
    if asks_for_a_number && sentences.iter().any(|sentence| has_a_number(sentence)) {
        sentences.retain(|sentence| has_a_number(sentence));
    }
    sentences
        .into_iter()
        .filter(|sentence| sentence.len() > 12)
        .map(|sentence| {
            let numbers = encoder.embed(sentence);
            let near = sense::dot(&numbers, &asked);
            (sentence.to_string(), (near + sense::dot(&numbers, &named)) / 2.0, near)
        })
        .max_by(|one, other| one.1.total_cmp(&other.1))
}

/// "And for 3.3 V", "what about blue": the question before with that in the place of its own number or color.
fn with_another_value(question: &str, about: &Answer, cx: &Context<'_>) -> Option<Answer> {
    const COLORS: &str = "red green blue yellow white orange pink purple infrared ir";
    if about.voice.as_deref() != Some("ask/a-formula") && about.voice.as_deref() != Some("ask/a-sum") {
        return None;
    }
    let is_a_color = |word: &str| COLORS.split_ascii_whitespace().any(|known| known == word);
    // "Yellow violet red gold resistor" reads the bands of one, and "how do I make the light blue" is about a light: what names
    // more than one color or a number is a question of its own.
    const UNITS: &str = "v volt volts ma milliamp milliamps a amp amps mah ohm ohms kilohm kilohms k w watt watts mw hz khz hertz ms s second seconds minutes hours";
    let words_before = said_words(&about.asked);
    let is_a_value = |word: &str| is_a_color(word) || word.starts_with(|letter: char| letter.is_ascii_digit()) || wires::is_in(word, UNITS);
    let names_more = telling(question).iter().any(|word| !is_a_value(word) && !words_before.contains(word));
    if names_more || said_words(question).iter().filter(|word| is_a_color(word)).count() > 1 {
        return None;
    }
    // What a unit is a unit of: volts take the place of volts, and "wait 5 seconds" never that of 50 mA.
    const KINDS: [(&str, &str); 7] = [
        ("voltage", "v volt volts"),
        ("current", "ma milliamp milliamps a amp amps"),
        ("charge", "mah ah"),
        ("resistance", "ohm ohms k kilohm kilohms"),
        ("power", "w watt watts mw"),
        ("beats", "hz khz hertz"),
        ("time", "ms s sec second seconds minute minutes hour hours day days"),
    ];
    let kind_of = |unit: &str| KINDS.iter().find(|(_, units)| wires::is_in(unit, units)).map_or("", |(kind, _)| *kind);
    // A figure with its unit, written together or apart: "3.3v", "20 mA". Where it stands, of what kind it is, and the unit.
    let figures = |text: &str| -> Vec<(usize, usize, &'static str, String)> {
        let mut found = Vec::new();
        let mut from = 0;
        while let Some(at) = text[from..].find(|letter: char| letter.is_ascii_digit()).map(|at| from + at) {
            let digits = text[at..].find(|letter: char| !(letter.is_ascii_digit() || letter == '.')).map_or(text.len(), |length| at + length);
            let digits = if text[..digits].ends_with('.') { digits - 1 } else { digits };
            let rest = &text[digits..];
            let blank = rest.len() - rest.trim_start_matches(' ').len();
            let unit: String = rest[blank..].chars().take_while(|letter| letter.is_alphabetic()).collect();
            let kind = kind_of(&unit.to_lowercase());
            let end = if kind.is_empty() { digits } else { digits + blank + unit.len() };
            found.push((at, end, kind, if kind.is_empty() { String::new() } else { unit }));
            from = end.max(at + 1);
        }
        found
    };
    let asked = &about.asked;
    let mut ways: Vec<String> = Vec::new();
    if let Some(color) = said_words(question).into_iter().find(|word| is_a_color(word)) {
        if let Some(before) = said_words(asked).into_iter().find(|word| is_a_color(word)) {
            ways.push(asked.to_lowercase().replacen(&before, &color, 1));
        }
    }
    if let Some((from, to, kind, _)) = figures(question).into_iter().next() {
        let new = &question[from..to];
        for (at, end, other, unit) in figures(asked).into_iter().rev().filter(|(_, _, other, _)| kind.is_empty() || other.is_empty() || *other == kind) {
            let new = if kind.is_empty() && !other.is_empty() { format!("{new} {unit}") } else { new.to_string() };
            ways.push(format!("{}{new}{}", &asked[..at], &asked[end..]));
        }
    }
    ways.into_iter().find_map(|way| {
        let mut answer = formulas::reply(&way, cx.board).or_else(|| sums::reply(&way))?;
        let is_new = answer.rows.iter().zip(&about.rows).any(|(row, before)| row.value != before.value) || answer.also != about.also;
        answer.asked = way;
        is_new.then_some(answer)
    })
}

/// The question is read by itself and behind the one before it, and the surer reading is taken.
/// `is_a_wish` says that it wants something of what was said last, and does not stand by itself.
fn together(question: &str, is_a_wish: bool, cx: &Context<'_>, about: &Answer) -> Option<Answer> {
    if let Some(mut answer) = with_another_value(question, about, cx) {
        let asked = std::mem::take(&mut answer.asked);
        goes_on_from(&mut answer, about, question, false);
        answer.asked = asked;
        return Some(answer);
    }
    let mut alone = ByItself::of(question, cx, about);
    if is_a_wish {
        alone.telling = 0;
        alone.points = true;
        alone.is_by_rule = false;
    }
    if let Some(mut answer) = when_it_happens(question, &alone, about, cx) {
        let asked = std::mem::take(&mut answer.asked);
        goes_on_from(&mut answer, about, question, false);
        answer.asked = asked;
        return Some(answer);
    }
    if let Some(mut answer) = with_its_name(question, &alone, about, cx) {
        let asked = std::mem::take(&mut answer.asked);
        goes_on_from(&mut answer, about, question, false);
        answer.asked = asked;
        return Some(answer);
    }
    if alone.telling > 2 && alone.handicap() == 0.0 || alone.stands() && (alone.telling > 1 || alone.is_by_rule) {
        return Some(alone.answer);
    }
    if let Some(mut answer) = with_another_part(question, about, cx).or_else(|| only_that(question, about, cx)) {
        let asked = std::mem::take(&mut answer.asked);
        goes_on_from(&mut answer, about, question, false);
        answer.asked = asked;
        return Some(answer);
    }
    if alone.stands() {
        return Some(match on_the_same_thing(question, &alone, about, cx) {
            Some(mut answer) => {
                goes_on_from(&mut answer, about, question, true);
                answer
            }
            None => alone.answer,
        });
    }
    let read = readings(question, alone, cx, about);
    let mut answer = match taken(&read) {
        Taken::Whole(_) => read.whole.0,
        Taken::WithSubject(_) => note_answer(read.with_subject.first()?.0),
        Taken::TheSame => match in_what_was_said(about, question).or_else(|| asks_which(&read)) {
            Some(answer) => answer,
            None => return Some(read.alone.answer),
        },
        Taken::Alone => return Some(read.alone.answer),
        // Round 25: the question by itself has a best guess, and the one before brings no other note near: it stays a guess,
        // with the others below it, as it is when it is asked first.
        Taken::Unsure if keeps_its_guess(&read) || read.alone.is_a_property => return Some(read.alone.answer),
        Taken::Unsure => match asks_which(&read) {
            Some(answer) => answer,
            None => return Some(read.alone.answer),
        },
    };
    with_the_time(&mut answer, question);
    let adds = !answer.found_nothing();
    goes_on_from(&mut answer, about, question, adds);
    Some(answer)
}

/// "How many devices can I connect" is asked of a web server, and after a word on I2C of the bus. One thing is named, and a
/// note that fits it and what was spoken of is surer than the one that was found alone.
fn on_the_same_thing(question: &str, alone: &ByItself, about: &Answer, cx: &Context<'_>) -> Option<Answer> {
    const SURER: f32 = 0.9;
    let subject = subject_of(about);
    let asks_what_it_is = said_words(question).windows(2).any(|pair| pair[0] == "what" && matches!(pair[1].as_str(), "is" | "are"));
    let is_a_pair = alone.answer.voice.as_deref() == Some("ask/side-by-side");
    if subject.is_empty() || asks_what_it_is || is_a_pair || alone.sure >= 0.97 {
        return None;
    }
    let found = decide::weighed(&Asked::of(&with_the_subject(question, &subject), cx.board));
    let best = found.first().filter(|one| one.helps >= SURER && !about.told.contains(&one.note.id.as_str()))?;
    // It has to be on both: a word of the question and one of what was spoken of stand in it.
    let words = words_of(&format!("{} {} {}", best.note.title, best.note.ask, best.note.say));
    let has_one_of = |wanted: Vec<String>| wanted.iter().any(|word| words.iter().any(|said| said == word || said.strip_suffix('s') == Some(word.as_str()) || word.strip_suffix('s') == Some(said.as_str())));
    let is_another = alone.note.is_none_or(|(id, _)| id != best.note.id) && has_one_of(telling(&subject)) && has_one_of(telling(question));
    is_another.then(|| note_answer(best.note))
}

/// "Turn it on at 6 pm", after a word on a relay. By itself she takes the light for it, as she does where nothing is named.
fn with_its_name(question: &str, alone: &ByItself, about: &Answer, cx: &Context<'_>) -> Option<Answer> {
    let is_put_together = alone.is_a_wish && alone.answer.practice.is_some() && !is_a_program(about);
    let subject = subject_of(about);
    let whole = with_the_subject(question, &subject);
    let points = said_words(question).iter().any(|word| IN_PLACE_OF_A_NAME.split_ascii_whitespace().any(|known| known == word));
    if !is_put_together || !points || subject.is_empty() {
        return None;
    }
    let mut answer = answered(&whole, *cx, None);
    let is_another = answer.practice.is_some() && answer.more != alone.answer.more;
    answer.asked = whole;
    is_another.then_some(answer)
}

/// "Turn on the light for 30 seconds", after a word on a motion sensor: when something moves. For the sensors that notice one
/// thing, and only where the wish says no time of its own.
fn when_it_happens(question: &str, alone: &ByItself, about: &Answer, cx: &Context<'_>) -> Option<Answer> {
    const EVENTS: &[(&str, &str)] = &[
        ("PIR sensor", "something moves"),
        ("HC-SR04", "something is near"),
        ("IR obstacle sensor", "something is near"),
        ("LDR", "it is dark"),
        ("button", "the button is pressed"),
        ("touch sensor", "i touch it"),
        ("reed switch", "the door opens"),
        ("tilt switch", "it is tilted"),
        ("soil moisture sensor", "the soil is dry"),
        ("rain sensor", "it rains"),
        ("flame sensor", "there is fire"),
        ("gas sensor", "there is gas"),
        ("sound sensor", "it is loud"),
        ("vibration sensor", "it shakes"),
    ];
    // It says itself when, or with what.
    const SAYS_WHEN: &str = "when if while as until once every after before at whenever unless button buttons knob remote phone press pressed typed";
    let says_when = said_words(question).iter().any(|word| SAYS_WHEN.split_ascii_whitespace().any(|known| known == word));
    if !alone.is_a_wish || says_when || alone.answer.practice.is_none() || is_a_program(about) {
        return None;
    }
    let things = next::names_of(about);
    let (_, event) = EVENTS.iter().find(|(name, _)| things.contains(name))?;
    let whole = format!("when {event}, {question}");
    let mut answer = answered(&whole, *cx, None);
    let is_another = answer.practice.is_some() && answer.more != alone.answer.more;
    answer.asked = whole;
    is_another.then_some(answer)
}

/// "Only the temperature", of a reading that has more in it.
fn only_that(question: &str, about: &Answer, cx: &Context<'_>) -> Option<Answer> {
    let rest = ["only ", "just "].iter().find_map(|begins| question.trim().strip_prefix(begins))?;
    let was_named = telling(&format!("{} {}", about.asked, about.title));
    let named = telling(rest);
    if named.is_empty() || !named.iter().all(|word| was_named.contains(word)) {
        return None;
    }
    let whole = format!("show {rest}");
    let mut answer = answered(&whole, *cx, None);
    answer.asked = whole;
    answer.practice.is_some().then_some(answer)
}

/// "Use a relay instead": the wish before with that in the place of what it drove, or of what it listened to.
fn with_another_part(question: &str, about: &Answer, cx: &Context<'_>) -> Option<Answer> {
    const DRIVEN: &[&str] = &["light", "led", "lamp", "bulb", "buzzer", "relay", "motor", "fan", "pump", "servo", "siren"];
    const HEARD: &[&str] = &["button", "knob", "potentiometer", "ldr", "pir", "switch", "touch"];
    let words = said_words(question);
    if !words.iter().any(|word| word == "instead") || !is_a_program(about) {
        return None;
    }
    let in_place = [DRIVEN, HEARD].iter().find_map(|kind| {
        let new = words.iter().find(|word| kind.contains(&word.as_str()))?;
        let old = words_of(&about.asked).into_iter().rev().find(|word| kind.contains(&word.as_str()) && word != new)?;
        Some((old, new.clone()))
    });
    // "Make it blink instead": the deed in the place of being switched on.
    let asked = about.asked.to_lowercase();
    let whole = match in_place {
        Some((old, new)) => asked.replacen(&old, &new, 1),
        None => {
            let deed = words.iter().find(|word| matches!(word.as_str(), "blink" | "flash" | "beep"))?;
            let (on, rest) = ["turn on", "switch on", "light up"].iter().find_map(|on| asked.split_once(on).map(|(before, after)| (before.to_string(), after.to_string())))?;
            format!("{on}{deed}{rest}")
        }
    };
    let mut answer = answered(&whole, *cx, None);
    if answer.practice.is_none() || answer.more == about.more {
        return None;
    }
    answer.asked = whole;
    Some(answer)
}

/// "Every 5 seconds": the lines of the note have one second in them, and get the time that was named.
fn with_the_time(answer: &mut Answer, question: &str) {
    let words = said_words(question);
    let time = words.windows(2).find_map(|pair| {
        let number: f32 = pair[0].parse().ok()?;
        let unit = match pair[1].as_str() {
            "ms" | "milliseconds" | "millisecond" | "milsec" => 1.0,
            "s" | "sec" | "secs" | "second" | "seconds" => 1000.0,
            "min" | "mins" | "minute" | "minutes" => 60_000.0,
            "hour" | "hours" => 3_600_000.0,
            _ => return None,
        };
        Some((number * unit).round() as u64)
    });
    let has_one_beat = answer.more.matches("Every::ms(").count() == 1 && answer.practice.is_none();
    let Some(time) = time.filter(|time| has_one_beat && (1..=86_400_000).contains(time)) else {
        return;
    };
    let Some(from) = answer.more.find("Every::ms(").map(|at| at + "Every::ms(".len()) else {
        return;
    };
    let length = answer.more[from..].find(|letter: char| !(letter.is_ascii_digit() || letter == '_')).unwrap_or(0);
    if length > 0 {
        answer.more.replace_range(from..from + length, &time.to_string());
    }
}

/// Whether what was said explains an error of the compiler.
fn is_of_an_error(about: &Answer) -> bool {
    about.voice.as_deref().is_some_and(|voice| voice.starts_with("ask/code-") || voice == "ask/an-error") && !about.also.is_empty()
}

/// The sentences that say what to write, where there are some: the others say what is wrong.
fn how_to_mend(told: &str) -> String {
    const SAYS_WHAT_TO_DO: &[&str] = &["instead", "write ", "put ", "add ", "lend ", "take ", "give ", "declare", "change ", "use ", "make ", "try "];
    let sentences: Vec<&str> = told.split_inclusive(". ").filter(|sentence| SAYS_WHAT_TO_DO.iter().any(|word| sentence.to_lowercase().contains(word))).collect();
    match sentences.last() {
        Some(last) => last.trim().to_string(),
        None => told.to_string(),
    }
}

/// The sentence of the last answer that answers this one.
fn in_what_was_said(about: &Answer, question: &str) -> Option<Answer> {
    // What an error means and how it is mended stands under what she says of it.
    let is_an_error = is_of_an_error(about);
    let named = with_the_subject(question, &subject_of(about));
    let told = if is_an_error { how_to_mend(&about.also) } else { about.text.clone() };
    let (sentence, ..) = nearest_sentence(&told, question, &named).filter(|(_, both, near)| is_an_error || *both >= IN_THERE && *near >= IN_ITS_OWN_WORDS)?;
    Some(Answer {
        also: sentence,
        more: about.more.clone(),
        put: about.put,
        lesson: about.lesson,
        related: about.related.clone(),
        ..begun(about.title.clone(), "in-there").in_the_manner(about.manner)
    })
}

/// Whether the best guess of the question by itself is shown as it is: nothing found with the question before is another note that
/// comes near.
fn keeps_its_guess(read: &Readings) -> bool {
    const ANOTHER_NOTE: f32 = 0.5;
    let guessed = read.alone.note.map(|(id, _)| id);
    let another = read.with_subject.first().is_some_and(|(note, helps)| *helps >= ANOTHER_NOTE && guessed != Some(note.id.as_str()));
    read.alone.answer.guess && !another
}

/// Which of these is meant: what was found with the question before comes first.
fn asks_which(read: &Readings) -> Option<Answer> {
    const NEAR: f32 = 0.15;
    let mut rows: Vec<(String, String)> = read.with_subject.iter().filter(|(_, helps)| *helps >= NEAR).map(|(note, _)| (note.title.clone(), note.title.clone())).collect();
    if rows.is_empty() {
        return None;
    }
    let (whole, _) = &read.whole;
    let of_the_whole = whole.offers().into_iter().filter(|_| whole.manner == Manner::Choose || whole.guess);
    let alone = read.alone.note.and_then(|(id, helps)| answers::find(id).filter(|_| helps >= 0.4)).map(|note| (note.title.clone(), note.title.clone()));
    for row in alone.into_iter().chain(of_the_whole) {
        if !rows.contains(&row) {
            rows.push(row);
        }
    }
    rows.truncate(3);
    Some(Answer { related: rows, ..begun("Which of these do you mean?", "which-one").in_the_manner(Manner::Choose) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cx() -> Context<'static> {
        Context { board: boards::find("esp32-c3-supermini").unwrap(), source: "", help: None, problem: None, lesson: None }
    }

    /// The answer to the last of a few questions, one after the other.
    fn after(turns: &[&str]) -> Answer {
        let mut last: Option<Answer> = None;
        for turn in turns {
            last = Some(ask_next(turn, cx(), last.as_ref()));
        }
        last.expect("something was asked")
    }

    #[test]
    fn plain_words_name_nothing_and_names_do() {
        assert!(telling("can you give me the whole code please").is_empty());
        assert!(telling("I don't get it, what does that mean?").is_empty());
        assert_eq!(telling("why does the servo shake"), ["servo", "shake"]);
        assert!(is_a_name("servo") && is_a_name("wifi") && !is_a_name("code") && !is_a_name("nanginginig"));
    }

    /// Round 26: whoever types "esp32 http request" after a word on the stack asks for that, and not for more of the stack.
    #[test]
    fn a_subject_that_is_named_stands_by_itself() {
        if sense::goes_on().is_none() {
            return;
        }
        for (first, then) in [
            ("What is the stack?", "esp32 http request"),
            ("what does the port mean", "esp32 spi interface"),
            ("this resistor is burning", "esp32 serial example"),
            ("pico reset when motor turn on", "rust struct example"),
        ] {
            let (alone, answer) = (after(&[then]), after(&[first, then]));
            assert!(answer.title == alone.title && answer.goes_on_from.is_none(), "{first} / {then}: {}, not {}", answer.title, alone.title);
        }
        // And what leans on the one before still does.
        assert_ne!(after(&["how do i use a servo", "with wifi"]).title, "Joining Wi-Fi");
    }

    /// Round 27: in a talk every question but the first has one before it, and what a thing is has to be told there as well.
    #[test]
    fn one_thing_is_told_in_a_talk_as_well() {
        if sense::goes_on().is_none() {
            return;
        }
        for (first, then, wanted) in [
            ("rust vec remove by value", "what is a max31865", "MAX31865"),
            ("how does a capacitor work", "what is an igbt", "IGBT"),
            ("a4988 vs drv8825", "box vs rc in rust", "Box or Rc?"),
            ("what is an igbt", "bme280 vs dht22", "BME280 or DHT22?"),
        ] {
            assert_eq!(after(&[first, then]).title, wanted, "{first} / {then}");
        }
        // She has no note on it, and what the bank has is of the IGBT and not of the servo.
        let of_another = after(&["how do i use a servo", "how to use an igbt with esp32"]);
        assert!(!of_another.title.to_lowercase().contains("servo"), "{}", of_another.title);
        // What an actuator is, and not what a servo is.
        assert_eq!(after(&["how do i use a servo", "what is an actuator"]).title, "Actuator");
        // What was said just now is not said again: the sentence in it is.
        assert_eq!(after(&["what is mqtt", "what is a broker"]).voice.as_deref(), Some("ask/in-there"));
        // And what leans on the one before still does: "the accuracy" is that of the sensor.
        assert_ne!(after(&["how do i use an hc-sr04", "what resistors for it"]).title, "Resistor");
        assert_ne!(after(&["how do i use a bme280", "what is the accuracy"]).title, "Accuracy");
        assert_eq!(after(&["what is accuracy"]).title, "Accuracy");
    }

    /// Round 27: 823 plain questions were asked behind another one, and each of these had been answered better alone.
    #[test]
    fn a_question_that_names_its_own_thing_stands_in_a_talk() {
        if sense::goes_on().is_none() {
            return;
        }
        for (first, then, wanted) in [
            // The usual question of an LED comes near, and says nothing of a lamp or a board.
            ("blink the led every second", "why the lamp flickers", "A light that flickers"),
            ("blink the led every second", "is board broken", "Is my board broken?"),
            ("blink the led every second", "how do i tell if the board is dead", "Is my board broken?"),
            ("how do i connect an oled", "why the serial monitor show nothing", "When the serial monitor stays empty"),
            // "Repeat" is no wish to hear it again here, and "the short" none for fewer words.
            ("how do i connect an oled", "how do i repeat a lesson", "Doing a lesson again"),
            ("bme280 vs dht22", "fix the short", "A short circuit"),
            // A lesson that speaks of it is no better than the note.
            ("blink the led every second", "please explain this borrow error", "When the borrow checker complains"),
            ("why is my esp32 not connecting", "this wire is hot", "A short circuit"),
            ("why is my esp32 not connecting", "how to debug", "Finding a mistake"),
            ("how does a capacitor work", "why is my reading always zero", "When a sensor gives nothing"),
            // These are asked of the window.
            ("how do i use a servo", "whats this software about", "What Liyab is"),
            ("rust vec remove by value", "i don't know what to do in this step", "A hint"),
            ("how does a capacitor work", "our teacher wants to use this for 40 students", "Liyab in a class"),
            ("how do i use a servo", "how do i know that my upload worked", "Is it working?"),
            ("esp32-c3 vs esp32-s3", "pinout of my board", "ESP32-C3 Super Mini"),
            ("why is my esp32 not connecting", "as vs try_into", "as or try_into?"),
            ("bme280 vs dht22", "BME280 vs DHT22?", "BME280 or DHT22?"),
            // What a word means is not in a text that does not have the word.
            ("how does a capacitor work", "what is a heartbeat", "Which of these do you mean?"),
            // And these still lean on the one before.
            ("how do i use a servo", "it shakes", "A servo that shakes"),
            ("what is a variable", "what types are there", "Which type a variable has"),
            ("how do i use a button", "do i need a resistor", "Does a button need a resistor?"),
        ] {
            assert_eq!(after(&[first, then]).title, wanted, "{first} / {then}");
        }
        let explains = |turns: &[&str]| after(turns).title;
        assert_eq!(explains(&["why is my esp32 not connecting", "can you explain my code"]), explains(&["can you explain my code"]));
        // To hear it again is still a wish.
        assert_eq!(explains(&["what is a variable", "repeat that please"]), explains(&["what is a variable"]));
    }

    #[test]
    fn waits_are_made_shorter_and_longer() {
        let lines = "loop {\n    board.led.toggle();\n    wait_ms(500);\n    wait_ms(20);\n}";
        let (made, change) = with_other_waits(lines, 2.0, true).unwrap();
        assert!(made.contains("wait_ms(250)") && made.contains("wait_ms(20)"), "{made}");
        assert_eq!(change, "500 is 250 now.");
        let (made, _) = with_other_waits("let mut tick = Every::ms(1000);", 3.0, false).unwrap();
        assert_eq!(made, "let mut tick = Every::ms(3000);");
        assert!(with_other_waits("servo.turn_to(90, 500);", 2.0, true).is_none());
        assert_eq!(how_much("make it 3 times faster"), 3.0);
        assert_eq!(how_much("a bit faster"), 1.5);
        assert_eq!(how_much("make it faster"), 2.0);
    }

    #[test]
    fn a_row_is_chosen_by_its_place() {
        let which = |said: &str| which_row(&said_words(said));
        assert_eq!(which("the second one please"), Some(Act::Second));
        assert_eq!(which("number two"), Some(Act::Second));
        assert_eq!(which("1"), Some(Act::First));
        assert_eq!(which("the last one"), Some(Act::Third));
        for said in ["can i use two", "what if i have three", "the first line", "i want 2 of them", "one"] {
            assert_eq!(which(said), None, "{said}");
        }
    }

    #[test]
    fn rust_is_left_out_where_it_names_nothing() {
        for (said, plain) in [
            ("rust code for it", Some("code for it")),
            ("how do i do that in Rust?", Some("how do i do that")),
            ("in rust", None),
            ("what is rust", None),
            ("why does rust do that", None),
        ] {
            assert_eq!(without_rust(said).as_deref(), plain, "{said}");
        }
    }

    #[test]
    fn two_questions_become_one() {
        assert_eq!(joined("How do I use a servo?", "can I use two"), "How do I use a servo, can I use two");
        let long = "when it is dark turn on the light, use pin 3, and beep twice, but only at night, and show the number on the display, with a relay instead";
        assert!(joined(long, "every 5 seconds").starts_with("when it is dark turn on the light, every 5 seconds"));
    }

    #[test]
    fn she_goes_on_from_what_was_asked() {
        if crate::sense::taught().is_none() || crate::sense::goes_on().is_none() {
            return;
        }
        for (turns, title) in [
            (&["how do i use a servo", "make it sweep"][..], "Sweeping a servo"),
            (&["how do i use a servo", "can i use two"], "More than one servo"),
            (&["how do i use a servo", "thanks", "can i use two"], "More than one servo"),
            // The card of a part is not the note behind it, and all code is Rust here.
            (&["how do i use a ds18b20", "getting it detected and temperature read"], "The temperature of water, milk or dough"),
            (&["how do i use an oled display", "rust code for it"], "OLED display: wires and code"),
            (&["how do i use an oled display", "how do i set it up"], "OLED display: wires and code"),
            (&["how do i print something", "on the same line"], "Printing on the same line"),
            (&["how do i wait 2 seconds", "does it stop everything"], "Doing two things without waiting"),
            (&["how do i use a servo", "how does it work"], "How a servo works"),
            (&["how do i use a dht11", "is it digital or analog"], "DHT22, in short"),
        ] {
            let answer = after(turns);
            // Where she is not quite sure it is the first of the choices.
            let is_first = answer.manner == Manner::Choose && answer.related.first().is_some_and(|(first, _)| first == title);
            assert!(answer.title == title || is_first, "{turns:?}: {} {:?}", answer.title, answer.related);
            assert!(answer.goes_on_from.is_some(), "{turns:?}");
        }
        // A question that stands by itself is not dragged along.
        let alone = after(&["how do i use a servo", "what is a variable"]);
        assert!(alone.goes_on_from.is_none(), "{}", alone.title);
    }

    #[test]
    fn she_gives_what_is_wanted_of_the_last_answer() {
        if crate::sense::taught().is_none() || crate::sense::goes_on().is_none() {
            return;
        }
        let wish = "when it is dark turn on the light";
        let whole = after(&[wish, "give me the full code"]);
        assert!(whole.practice.is_some() && whole.voice.as_deref() == Some("ask/whole-sketch"), "{}", whole.title);
        let lines = after(&[wish, "explain the code line by line"]);
        assert!(lines.also.lines().count() >= 5 && lines.voice.as_deref() == Some("ask/line-by-line"), "{}: {}", lines.title, lines.also);
        let whole_after_lines = after(&[wish, "explain the code line by line", "give me the full code"]);
        assert!(whole_after_lines.practice.is_some() && whole_after_lines.also.is_empty(), "{}", whole_after_lines.also);
        let wires = after(&[wish, "can you draw the circuit"]);
        assert!(!wires.wires.is_empty(), "{}", wires.title);
        let parts = after(&[wish, "what parts do i need"]);
        assert!(parts.also.contains("LDR"), "{}: {}", parts.title, parts.also);
        let slower = after(&["how do i blink the led", "make it slower"]);
        assert!(slower.more.contains("1000"), "{}: {}", slower.title, slower.more);
        let instead = after(&[wish, "use a relay instead"]);
        assert!(instead.more.contains("relay") && instead.practice.is_some(), "{}: {}", instead.title, instead.more);
        let twice = after(&[wish, "slower", "use a relay instead"]);
        assert!(twice.more.contains("relay"), "{}: {}", twice.title, twice.more);
        let servo = after(&["how do i use a servo", "give me the full code"]);
        assert!(servo.practice.is_some_and(|practice| practice.code.contains("Servo::new")), "{}", servo.title);
    }

    /// Round 25: what the sets of others showed (`docs/research/round25`).
    #[test]
    fn the_usual_next_question_is_known_by_its_thing() {
        if crate::sense::taught().is_none() || crate::sense::next().is_none() {
            return;
        }
        for (turns, title) in [
            (&["how do i use a pir sensor", "what is its range"][..], "How far a motion sensor sees"),
            (&["stepper motor code", "it only vibrates"], "A stepper motor that only hums"),
            (&["lcd 16x2 code", "it only shows boxes"], "An LCD with blocks or no letters"),
            (&["what is a struct", "how do i print it"], "Printing a struct or an enum"),
            (&["paano gumamit ng lcd", "walang lumalabas"], "An LCD with blocks or no letters"),
            (&["how do i use a servo", "what can i build with it"], "What people build with it"),
            (&["bme280 vs dht22", "how do i connect the first one"], "BME280: wires and code"),
        ] {
            let answer = after(turns);
            assert_eq!(answer.title, title, "{turns:?}");
            assert!(answer.goes_on_from.is_some(), "{turns:?}");
        }
        // What has an exact answer by itself keeps it, and a name alone wants the thing.
        for (turns, voice) in [
            (&["Why is the LED inverted?", "How can I blink faster?"][..], "ask/no-timing"),
            (&["what is a register", "how can I change the timing of this"], "ask/no-timing"),
            (&["what does turn_to do", "servo"], "ask/kit-servo"),
        ] {
            assert_eq!(after(turns).voice.as_deref(), Some(voice), "{turns:?}");
        }
        // A wish is no trouble, however near the words are.
        assert_ne!(after(&["how do i use a stepper motor", "make it move"]).title, "A stepper motor that only hums");
        // "It" is the thing that was spoken of, and what a sensor notices is when it happens.
        let relay = after(&["how do i use a relay", "turn it on at 6 pm"]);
        assert!(relay.more.contains("relay"), "{}: {}", relay.title, relay.more);
        let motion = after(&["pir motion sensor", "turn on the light for 30 seconds"]);
        assert!(motion.practice.is_some() && motion.title.contains("moves"), "{}", motion.title);
    }

    #[test]
    fn a_best_guess_stays_one_after_another_question() {
        let (question, sure) = ("Do I really need a flyback diode if I am using a MOSFET for the pump motor?", "how do i find the mac address");
        for first in ["which pins for the rfid", "how does a servo work", "what is ena"] {
            for then in [question, sure] {
                let (alone, answer) = (after(&[then]), after(&[first, then]));
                assert_eq!((answer.title.as_str(), answer.guess), (alone.title.as_str(), alone.guess), "{first}, {then}");
            }
        }
    }

    #[test]
    fn thanks_and_doubts_are_heard_in_a_talk() {
        if crate::sense::taught().is_none() || crate::sense::goes_on().is_none() {
            return;
        }
        let begin = "the sensor is giving wrong numbers";
        let voice = |then: &str| after(&[begin, then]).voice.unwrap_or_default();
        for said in ["Good explanation, thank you.", "That works! Thanks!", "No I just wanted to thank you.", "Thank you, that is all I need for now!"] {
            assert!(voice(said).starts_with("ask/talk-thanks"), "{said}: {}", voice(said));
        }
        assert_eq!(voice("Are you sure about that"), "ask/when-i-am-wrong");
        assert!(voice("Well, thanks for nothing then.").starts_with("ask/talk-wrong"));
        assert_eq!(voice("What can you help me with?"), "ask/who-is-lia");
        assert!(!voice("thanks, now explain what a servo is").starts_with("ask/talk-"));
    }

    #[test]
    fn another_number_and_another_board_are_put_in() {
        if crate::sense::taught().is_none() || crate::sense::goes_on().is_none() {
            return;
        }
        let five = after(&["what resistor for a red led at 5v"]);
        let less = after(&["what resistor for a red led at 5v", "and for 3.3v"]);
        assert!(less.title == five.title && less.rows[0].value != five.rows[0].value, "{}: {}", less.title, less.rows[0].value);
        for (next, value) in [("what about a blue one", "5 V"), ("and 20 mA", "20 mA")] {
            let other = after(&["what resistor for a red led at 5v", next]);
            assert!(other.title == five.title && other.rows.iter().any(|row| row.value.contains(value)), "{next}: {} {:?}", other.title, other.rows);
        }
        let bands = after(&["what resistor for a red led at 5v", "yellow violet red gold resistor"]);
        assert!(bands.rows.iter().any(|row| row.value.contains("4.7k")), "{}: {:?}", bands.title, bands.rows);
        assert_ne!(after(&["what resistor for a red led at 5v", "how do i make the light blue"]).title, five.title);
        let battery = "how long will a 2000 mah battery last at 50 ma";
        assert_ne!(after(&[battery, "how do i wait 5 seconds"]).title, after(&[battery]).title);
        let more = after(&[battery, "what if it is 3000 mah"]);
        assert!(more.title == after(&[battery]).title && more.rows != after(&[battery]).rows, "{}: {:?}", more.title, more.rows);
        let there = after(&["how do i use a servo", "can i do that on the pico"]);
        assert!(there.title == "Raspberry Pi Pico" && there.also.contains("PIN_A is GP"), "{}: {}", there.title, there.also);
        let radio = after(&["how do i join wifi", "can i do that on the pico"]);
        assert_eq!(radio.voice.as_deref(), Some("ask/no-radio-there"), "{}", radio.title);
        let again = after(&["how do i use a servo", "say that again"]);
        assert_eq!(again.voice.as_deref(), Some("ask/wire-servo"));
        // The buttons under lines ask what she understands.
        let servo = after(&["how do i use a servo"]);
        // Round 30: all of it in one sketch is a press on "New sketch" now, so only the lines are left to ask about.
        assert!(servo.may_be_asked.len() == 1 && servo.practice.is_some(), "{:?}", servo.may_be_asked);
    }

    #[test]
    fn every_wish_has_a_name_the_judge_knows() {
        if let Some(judge) = crate::sense::goes_on() {
            let known: BTreeSet<&str> = NAMES.iter().map(|(name, _)| *name).collect();
            let taught: BTreeSet<&str> = judge.names.iter().map(String::as_str).collect();
            assert_eq!(known, taught, "run docs/research/round25/goes_on.py");
        }
    }
}
