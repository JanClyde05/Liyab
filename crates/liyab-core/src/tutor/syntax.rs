//! Round 22: a dictionary of the words of Arduino and of the forms of Rust.
//!
//! "digitalWrite in Rust", "how do I split a string", "list comprehension in Rust": who comes from Arduino or from
//! another language asks for a word, and the answer is the same for everybody. Of 74 words of the Arduino IDE she knew
//! 25, of 121 forms of Rust 66, of 105 words of C++ 43, of 146 words of Python and MicroPython 8, and of 113 words of
//! the usual libraries 18. She had notes on most of them, and they are found by what a question means and not by a bare
//! word. `answers/syntax.toml` leads each word to its note or to the card of a part, or has the sentence and the lines
//! itself.
//!
//! Only a question that asks for the word and nothing else is answered here. "Why does my match need an underscore" goes
//! to the notes.

use super::wires::is_in;
use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    word: Vec<Word>,
}

#[derive(Deserialize)]
struct Word {
    name: String,
    #[serde(default)]
    also: String,
    /// Only Arduino and C have it, so it needs no "in Rust" beside it.
    #[serde(default)]
    arduino: bool,
    /// The note that answers.
    #[serde(default)]
    note: String,
    /// The part whose card answers, for a word that belongs to its library: "dht.readTemperature".
    #[serde(default)]
    part: String,
    #[serde(default)]
    say: String,
    #[serde(default)]
    lines: String,
    #[serde(default)]
    see: Vec<String>,
}

impl Word {
    /// Whether it has its own sentence and lines, and leads nowhere else.
    fn answers_itself(&self) -> bool {
        self.note.is_empty() && self.part.is_empty()
    }
}

fn words() -> &'static [Word] {
    static READ: OnceLock<Vec<Word>> = OnceLock::new();
    READ.get_or_init(|| {
        let file: File = toml::from_str(include_str!("../../answers/syntax.toml")).unwrap_or_else(|problem| panic!("answers/syntax.toml: {problem}"));
        file.word
    })
}

/// The words of a name or a question, in small letters: figures and low lines belong to them, marks do not, and "a" and
/// "the" say nothing. "i++" is an i and two marks that mean something together.
pub(super) fn plain(said: &str) -> Vec<String> {
    let said = said.to_lowercase().replace(['\'', '\u{2019}'], "").replace("c++", " cpp ").replace("++", " plusplus ");
    said.split(|letter: char| !(letter.is_alphanumeric() || letter == '_'))
        .filter(|word| !word.is_empty() && !matches!(*word, "a" | "an" | "the" | "my" | "some"))
        .map(str::to_string)
        .collect()
}

/// Every way to write a word, the longest first.
fn names() -> &'static [(Vec<String>, usize)] {
    static READ: OnceLock<Vec<(Vec<String>, usize)>> = OnceLock::new();
    READ.get_or_init(|| {
        let mut names: Vec<(Vec<String>, usize)> = words()
            .iter()
            .enumerate()
            .flat_map(|(at, word)| std::iter::once(word.name.as_str()).chain(word.also.split('|')).map(move |way| (plain(way), at)))
            .filter(|(words, _)| !words.is_empty())
            .collect();
        names.sort_by_key(|(words, _)| std::cmp::Reverse((words.len(), words.iter().map(String::len).sum::<usize>())));
        names
    })
}

/// What stands beside a word when somebody asks how it is written.
const ASKS: &str = "how do i we you to can could should would use using used write writing written make making create creating declare declaring define \
    defining do does work works working syntax example examples sample code form whats what is are in on for of with this that rust embedded liyab arduino \
    c cpp python micropython circuitpython javascript java like equivalent equivalents version instead replace replacement translate alternative same as please show me tell give explain help let know \
    want need learn simple basic way correct right proper get function functions keyword statement command operator expression there any have has exist \
    exists sketch program ide value values and it be done esp32 esp8266 pico raspberry pi uno nano stm32 purpose used explained tutorial";
/// Signs that the language is meant, and no thing on the table.
const OF_THE_LANGUAGE: &str = "rust syntax arduino cpp python micropython circuitpython javascript java equivalent equivalents";
/// Single words of everyday that mean something else on most days: they need such a sign beside them.
const EVERYDAY: &str = "map random tone delay abs pow min max switch class classes byte float floats long int double array arrays string strings slice slices \
    const constant constants static mod module modules use pub public crate crates macro macros derive async await range ranges for while loop if elif \
    break continue return function functions parameters borrow borrowing reference references move moving copy clone unsafe attribute attributes feature \
    features test tests comment comments char character characters bool boolean booleans variable variables let sort sorting interrupt interrupts print \
    format formatting swap drop round rounding floor ceil sum contains includes dyn where define include pointer pointers free setup high low objects \
    match trait traits generic generics lifetime lifetimes iterator iterators iter option result struct structs enum enums tuple tuples impl closure \
    closures shadowing modulo remainder division recursion assembly asm extern exception exceptions throw grid matrix dictionary dict concat split \
    uppercase lowercase reverse rev destructor truncate rc arc box vec vector vectors cell mut mutable from into cast casting xor hex binary cfg ownership \
    entry visibility default sin cos tan exponent decrement ternary increment str method methods cargo clippy volatile isr todo assert expect mutex mutexes \
    enumerate constrain define module global text template templates interface interfaces virtual override overloading none self push pop insert append list \
    length strip trim replace bytes filter zip exit quit halt abort equals thread threads package packages math power squared cubed upper lower join catch \
    finally raise except auto final duty sorted union protected private friend generator generators annotation annotations decorator decorators new delete \
    indent brackets braces parentheses quotient puts gets library libraries queue queues preferences send sync super dice input padding logging logger prepend gui website websites backend frontend wasm \
    not collect fold percentage duration accumulator arena composition criterion retain drain inherit subclass mock mocking negation unreachable channel object stdout stderr";

/// The word a question asks for, when it asks for nothing else.
fn wanted(question: &str) -> Option<&'static Word> {
    if question.len() > 100 {
        return None;
    }
    let mut said = plain(question);
    // "Serial.println from the Arduino C++ API": where a word comes from asks for nothing, when it is written as in a program.
    // "Move my code from Arduino to Rust" writes no word of a program.
    let is_written = |token: &str| token.trim_end_matches(['?', '.', ',', '!']).contains(['.', '(', '_']);
    if question.split_whitespace().any(is_written) {
        while let Some(at) = said.windows(2).position(|pair| pair[0] == "from" && is_in(&pair[1], OF_THE_LANGUAGE)) {
            said.remove(at);
        }
        said.retain(|word| word != "api");
    }
    let of_the_language = said.iter().any(|word| is_in(word, OF_THE_LANGUAGE));
    // "How do I test Liyab" asks about this program, and "delay in Liyab" about its word for the one of Arduino.
    let of_arduino = question.contains("()") || said.iter().any(|word| word == "liyab");
    names().iter().find_map(|(name, at)| {
        let word = &words()[*at];
        let from = said.windows(name.len()).position(|window| window == name.as_slice())?;
        let mut rest = said[..from].iter().chain(&said[from + name.len()..]);
        // "A replacement for Arduino": the loop is meant where nothing follows, or the language does.
        if matches!(name.as_slice(), [one] if one == "for") && said.get(from + 1).is_some_and(|next| !is_in(next, "loop in rust syntax statement keyword example work works do does")) {
            return None;
        }
        // "What is an Arduino used for" ends with a small word and asks for no loop.
        let is_the_end_of_it = from > 0 && from + 1 == said.len() && is_in(&said[from - 1], "used use uses good is are good made need needed stand stands look looking meant intended do does it");
        if matches!(name.as_slice(), [one] if one == "for") && is_the_end_of_it {
            return None;
        }
        // Rust has a map of its own, and it does another thing than the one of Arduino.
        if matches!(name.as_slice(), [one] if one == "map") && said.iter().any(|word| word == "rust") && !said.iter().any(|word| is_in(word, "arduino range ranges scale")) {
            return None;
        }
        // "Where is Arduino used" asks for a place.
        if matches!(name.as_slice(), [one] if one == "where") && from == 0 && !said.iter().any(|word| word == "rust") {
            return None;
        }
        let is_everyday = matches!(name.as_slice(), [one] if is_in(one, EVERYDAY));
        let is_meant = of_the_language || !is_everyday || (word.arduino && of_arduino);
        (is_meant && rest.all(|word| is_in(word, ASKS))).then_some(word)
    })
}

/// Round 27: words that mean the same in a question about Rust, what they mean first. "Rust add item to vector", "how to append to
/// a vector in rust" and "rust vec push" are one question, and she had known an answer to one of them.
const SAME: &[(&str, &str)] = &[
    ("vec", "vecs vector vectors"), ("array", "arrays"), ("string", "strings str text"), ("struct", "structs structure structures"), ("enum", "enums"),
    ("trait", "traits"), ("slice", "slices"), ("closure", "closures lambda lambdas"), ("macro", "macros"), ("module", "mod modules"), ("thread", "threads threading"),
    ("method", "methods"), ("field", "fields"), ("type", "types"), ("index", "indices indexes"), ("char", "chars character characters"), ("reference", "references ref refs"),
    ("int", "ints integer integers number numbers num i32 u32"), ("float", "floats f32 f64"), ("hex", "hexadecimal"), ("zero", "zeros zeroes"), ("global", "globals"),
    ("add", "adding append appending push pushing insert inserting"), ("loop", "loops looping iterate iterating iteration traverse walk"),
    ("convert", "converting converts conversion cast casting parse parsing turn transform"), ("join", "joining concat concatenate concatenating concatenation combine combining merge"),
    ("compare", "comparing comparison compares equality"), ("print", "printing prints output"), ("error", "errors"), ("handle", "handling handled"),
    ("many", "multiple several two 2 both"), ("pass", "passing passes"), ("return", "returning returns"), ("sort", "sorting sorts sorted"),
    ("reverse", "reversed reversing backwards descending"), ("split", "splitting splits"), ("round", "rounding rounds"), ("implement", "implementing implements impl implementation"),
    ("share", "sharing shared"), ("import", "importing imports"), ("check", "checking checks"), ("break", "breaking exit leave"), ("random", "rand"), ("sleep", "sleeping sleeps"),
    ("comment", "comments commenting"), ("clone", "cloning clones"), ("case", "insensitive insensitively"),
    ("parameter", "parameters param params argument arguments arg args"), ("mutable", "mut"), ("iterator", "iterators iter"), ("tuple", "tuples"),
    ("generic", "generics"), ("lifetime", "lifetimes"), ("option", "options"), ("result", "results"), ("bit", "bits"), ("pattern", "patterns"),
    ("key", "keys"), ("line", "lines"), ("letter", "letters"), ("word", "words"), ("file", "files"), ("task", "tasks"), ("channel", "channels"),
    ("future", "futures"), ("constant", "const consts constants"), ("queue", "queues"), ("pointer", "pointers ptr"), ("dependency", "dependencies"),
    ("remove", "removing removes delete deleting deletes erase"), ("find", "finding finds search searching locate"), ("variant", "variants"),
    ("attribute", "attributes"), ("bool", "boolean bools booleans"),
];
/// Words that say nothing of what is asked for.
const SAYS_NOTHING: &str = "a an the my your some this that these it its in on of for with and by over through across each all every at as from into out up rust how do does did i we you is \
    are be was can could should would will what whats why when where which who example examples sample syntax code program programming language lang tutorial explained explain please show me tell \
    give help make making create creating creates declare declaring define defining initialize initializing initialise init instantiate build construct new write writing generate generating get \
    getting use using used arduino value values item items element elements entry entries thing things variable variables mean means meaning works work working function functions fn func keyword statement \
    command operator expression simple basic best way ways proper right correct just only";
/// Between two of these "to" is kept: "string to int" and "int to string" are two things.
const KINDS_OF_VALUE: &str = "int float string char u8 i8 u16 hex binary bool byte bytes enum array slice vec u64 usize decimal ascii struct tuple json";

/// The words of a question or of a name in their plainest form: "rust add element to vector" is "add vec".
fn plain_form(said: &str) -> Vec<String> {
    let lowered = said.to_lowercase().replace("&str", " str ").replace("c++", " cpp ").replace("do while", " dowhile ").replace(['\'', '\u{2019}'], "");
    let words: Vec<&str> = lowered.split(|letter: char| !(letter.is_alphanumeric() || letter == '_')).filter(|word| !word.is_empty()).collect();
    let meant: Vec<&str> = words.iter().map(|word| SAME.iter().find(|(_, ways)| is_in(word, ways)).map_or(*word, |(meaning, _)| *meaning)).collect();
    let is_empty = |at: usize| is_in(words[at], SAYS_NOTHING) || is_in(meant[at], SAYS_NOTHING);
    let mut form: Vec<String> = Vec::new();
    for at in 0..words.len() {
        if words[at] == "to" {
            let follows = (at + 1..words.len()).find(|next| !is_empty(*next)).is_some_and(|next| is_in(meant[next], KINDS_OF_VALUE));
            // "Compare a string to a str" turns nothing into something else.
            if follows && !meant.contains(&"compare") && form.last().is_some_and(|word| is_in(word, KINDS_OF_VALUE)) {
                form.push("to".to_string());
            }
        } else if !is_empty(at) && form.last().map(String::as_str) != Some(meant[at]) {
            form.push(meant[at].to_string());
        }
    }
    form
}

/// The same without an order, where the order says nothing.
fn without_order(form: &[String]) -> Vec<String> {
    let mut words = form.to_vec();
    words.sort_unstable();
    words.dedup();
    words
}

/// Every name in its plainest form, in its order and without one.
fn plain_forms() -> &'static [BTreeMap<Vec<String>, usize>; 2] {
    static READ: OnceLock<[BTreeMap<Vec<String>, usize>; 2]> = OnceLock::new();
    READ.get_or_init(|| {
        let mut forms = [BTreeMap::new(), BTreeMap::new()];
        let ways = |word: &'static Word| std::iter::once(word.name.as_str()).chain(word.also.split('|'));
        // "Struct function" comes down to "struct" as well, and a struct alone asks for the word itself: that goes first.
        for is_itself in [true, false] {
            for (at, way) in words().iter().enumerate().flat_map(|(at, word)| ways(word).map(move |way| (at, way))) {
                let form = plain_form(way);
                let left = |nothing: &str| plain(way).iter().filter(|word| !is_in(word, nothing)).count();
                // "Create a vector" comes down to "vec", and asks for more than that word.
                let is_cut_down = form.len() == 1 && left(SAYS_NOTHING) != 1;
                // "Statement vs expression" comes down to the "vs", and "rust vs arduino" does as well.
                let is_nothing = form.iter().all(|word| is_in(word, "vs versus"));
                if is_nothing || is_cut_down || is_itself != (left("in rust") == 1) {
                    continue;
                }
                if !form.iter().any(|word| word == "to") {
                    forms[1].entry(without_order(&form)).or_insert(at);
                }
                forms[0].entry(form).or_insert(at);
            }
        }
        forms
    })
}

/// The word a question about Rust asks for in other words than it is written with here.
fn by_its_plain_form(question: &str) -> Option<&'static Word> {
    const ONLY_IN_RUST: &str = "rust arduino vec struct enum trait traits impl heapless embassy rtic defmt cortex borrowck rustc rustup cargo";
    if question.len() > 100 || !plain(question).iter().any(|word| is_in(word, ONLY_IN_RUST)) {
        return None;
    }
    // "When to use interrupts Arduino" asks for the when, and the word would be told by how it is written.
    if plain(question).iter().any(|word| word == "when") && !plain(question).iter().any(|word| word == "rust") {
        return None;
    }
    let form = plain_form(question);
    // "How to power arduino" wants volts, "rust map" is asked by somebody who never heard of the one of Arduino, and "rust on windows" is
    // about a computer. Each of them is a word of a program only beside one of these.
    const ONLY_BESIDE: [(&str, &str); 3] = [
        ("power", "rust function operator number"),
        ("map", "arduino function range ranges scale"),
        ("windows", "function method slice slices array arrays vec vector iterator"),
    ];
    let is_another_thing = |(name, beside): &(&str, &str)| form.len() == 1 && form[0] == *name && !plain(question).iter().any(|word| is_in(word, beside));
    if ONLY_BESIDE.iter().any(is_another_thing) {
        return None;
    }
    // "Rust it to number" leans on what was said before, and names little by itself.
    if form.len() == 1 && plain(question).iter().any(|word| matches!(word.as_str(), "it" | "this" | "that" | "them")) {
        return None;
    }
    let [in_order, without] = plain_forms();
    let found = in_order.get(&form).or_else(|| (!form.iter().any(|word| word == "to")).then(|| without.get(&without_order(&form))).flatten())?;
    Some(&words()[*found])
}

/// The note for who has a program in another language and wants it here. "How do I move my Arduino code to Rust" has a word
/// of Rust in it, `move`, and asks for something else.
fn brought_over(question: &str) -> Option<&'static Note> {
    const BRINGS: &str = "move moving port porting ports convert converting converts converter translate translating translates translator turn turning \
        turns change rewrite rewriting bring bringing migrate migrating transfer adapt transform transpile transpiler import";
    let said = plain(question);
    let names = |list: &str| said.iter().any(|word| is_in(word, list));
    if said.len() > 16 || names("library libraries driver drivers header headers on off error errors") {
        return None;
    }
    let is_of_arduino = said.windows(2).any(|pair| pair[0] == "arduino" && is_in(&pair[1], "code sketch sketches program programs"));
    let is_used_here = is_of_arduino && names("liyab here") && names("upload use using run open load paste copy put build verify work works");
    if names("ino") || is_used_here {
        return answers::find("how-from-arduino");
    }
    let goes = |ways: &str| said.windows(2).any(|pair| is_in(&pair[0], ways) && is_in(&pair[1], "rust liyab"));
    if !names(BRINGS) || !(goes("to into") || names("rewrite rewriting") && goes("in")) {
        return None;
    }
    let a_program = names("code sketch sketches program programs project projects");
    let from_arduino = said.windows(3).any(|three| three[0] == "arduino" && is_in(&three[1], "to into") && is_in(&three[2], "rust liyab"));
    let id = match (a_program, from_arduino) {
        (true, _) if names("arduino wiring") => "how-from-arduino",
        // Somebody who moves, and no program.
        (false, true) if names("moving move migrate migrating change") => return answers::find("arduino-sketch").filter(|_| said.len() <= 9),
        (false, true) => "how-from-arduino",
        (true, _) if names("c cpp") => "c-vs-rust",
        (true, _) if names("python micropython circuitpython") => "python-vs-rust",
        (true, _) if names("sketch sketches") && names("old existing") => "how-from-arduino",
        _ => return None,
    };
    answers::find(id)
}

/// Whether a note says of itself that it answers this very question, and it is neither the one that a list leads to nor
/// one that goes on from there. The note was written for it.
pub(super) fn belongs_to_another(question: &str, note: &str, see: &[String]) -> bool {
    static OWNERS: OnceLock<BTreeMap<String, Vec<String>>> = OnceLock::new();
    let bare = |said: &str| said.trim().trim_end_matches(['?', '.', '!']).to_lowercase();
    let owners = OWNERS.get_or_init(|| {
        let mut owners: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (owner, said) in declared_texts() {
            owners.entry(bare(&said)).or_default().push(owner);
        }
        owners
    });
    owners.get(&bare(question)).is_some_and(|owners| owners.iter().all(|owner| owner != note && !see.contains(owner)))
}

/// Round 27: "How do I use the crate heapless" is asked of the shelf, which has its version and puts it into the sketch.
fn is_on_the_shelf(question: &str) -> bool {
    let says_crate = words_of(question).iter().any(|word| is_in(word, "crate crates cargo dependency dependencies"));
    says_crate && crate::project::LIBRARIES.iter().any(|library| about_the_crate(question, library.name))
}

/// The name of the recording of what she says of a word.
fn voice_of(word: &Word) -> String {
    format!("ask/rust-{}", plain(&word.name).join("-").replace('_', "-"))
}

/// The answer to a question for a word: its note, the card of its part, or its own sentence and lines.
pub(super) fn answer(question: &str, board: &Board) -> Option<Answer> {
    if let Some(note) = brought_over(question) {
        let mut answer = note_answer(note);
        answer.also = figures_shown(note, &words_of(question), board);
        return Some(answer);
    }
    wanted(question)
        .or_else(|| by_its_plain_form(question))
        .filter(|word| !belongs_to_another(question, &word.note, &word.see) && !is_on_the_shelf(question))
        .map(|word| told(word, question, board))
}

/// Round 26: "rust closure return type" names a word of Rust, and one or two more that she has nothing on. What she knows of the word
/// is her best guess, and no more than that.
pub(super) fn near_by(question: &str, board: &Board) -> Option<Answer> {
    let said = plain(question);
    // What she knows of these says little of the word beside them: "rust crate clap", "rust trait solver".
    const TOO_WIDE: &str = "crate crates cargo cast casting trait traits function functions reference references string strings mod module modules static not error errors";
    let is_of_rust = said.first().is_some_and(|word| word == "rust") || said.ends_with(&["in".to_string(), "rust".to_string()]);
    if !is_of_rust || said.len() > 6 || said.iter().any(|word| is_in(word, "vs or versus error errors code cannot why")) {
        return None;
    }
    let (word, length, from) = names().iter().find_map(|(name, at)| said.windows(name.len()).position(|window| window == name.as_slice()).map(|from| (&words()[*at], name.len(), from)))?;
    let unknown = said[..from].iter().chain(&said[from + length..]).filter(|word| !is_in(word, ASKS)).count();
    if !(1..=2).contains(&unknown) || word.arduino || said[from..from + length].iter().all(|word| is_in(word, TOO_WIDE)) {
        return None;
    }
    let mut answer = told(word, question, board);
    answer.guess = true;
    Some(answer)
}

fn told(word: &'static Word, question: &str, board: &Board) -> Answer {
    if let Some(part) = wires::parts().find(&word.part) {
        return wires::shown(part, question, board);
    }
    if let Some(note) = answers::find(&word.note) {
        let mut answer = note_answer(note);
        answer.also = figures_shown(note, &words_of(question), board);
        return answer;
    }
    Answer {
        more: word.lines.trim_matches('\n').to_string(),
        put: !word.lines.is_empty(),
        lesson: word.see.iter().find_map(|id| answers::find(id)?.lesson.as_deref()),
        related: word.see.iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())).collect(),
        ..Answer::new(title_of(word), &word.say).said_as(voice_of(word)).in_the_manner(Manner::Code)
    }
}

/// "Sorting by a field in Rust", and "Version of Rust" as it is.
fn title_of(word: &Word) -> String {
    let says_so = plain(&word.name).iter().any(|word| word == "rust");
    if says_so { word.name.clone() } else { format!("{} in Rust", word.name) }
}

/// The note that goes on from a word that has none of its own.
pub(super) fn note_behind(recording: &str) -> Option<&'static Note> {
    let word = words().iter().find(|word| word.answers_itself() && voice_of(word).strip_prefix("ask/") == Some(recording))?;
    word.see.iter().find_map(|id| answers::find(id))
}

/// Everything she says here, for the recorder: the name of each recording and its words.
pub(super) fn spoken() -> impl Iterator<Item = (String, String)> {
    words().iter().filter(|word| word.answers_itself()).map(|word| (voice_of(word), word.say.clone()))
}

/// The lines of every word that has some, for whoever builds them: its name, and what stands in main.
pub(super) fn programs() -> impl Iterator<Item = (&'static str, &'static str)> {
    words().iter().filter(|word| !word.lines.is_empty()).map(|word| (word.name.as_str(), word.lines.trim_matches('\n')))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(question: &str) -> Option<String> {
        let board = boards::find("esp32-c3-supermini").unwrap();
        answer(question, board).and_then(|answer| answer.voice).map(|voice| voice.trim_start_matches("ask/").to_string())
    }

    #[test]
    fn a_word_of_arduino_is_known_in_rust() {
        for (question, wanted) in [
            ("digitalWrite in rust", "rust-digitalwrite"),
            ("what is the rust equivalent of analogRead?", "rust-analogread"),
            ("What is the Rust equivalent of Serial.println from the Arduino C++ API?", "rust-serial-print"),
            ("digitalWrite()", "rust-digitalwrite"),
            ("how do i use Serial.println", "rust-serial-print"),
            ("millis", "rust-millis"),
            ("map function in rust", "rust-map"),
            ("delay in rust", "rust-delay"),
            ("i++ in rust", "rust-plusplus"),
            ("#define in rust", "rust-define"),
            ("switch case in rust", "rust-switch-case"),
            ("ternary operator rust", "rust-ternary-operator"),
            ("PROGMEM", "rust-progmem"),
        ] {
            assert_eq!(voice(question).unwrap_or_default(), wanted, "{question}");
        }
    }

    /// Round 28: whoever wants to power a board was told how to raise a number to a power.
    #[test]
    fn a_plain_question_is_no_word_of_a_program() {
        for question in ["how to power arduino", "how do i power my esp32", "arduino how to power", "rust map", "rust on windows", "rust programming windows"] {
            let said = voice(question).unwrap_or_default();
            assert!(!["rust-pow", "rust-map", "rust-windows-and-chunks"].contains(&said.as_str()), "{question}: {said}");
        }
        for (question, wanted) in [("arduino map function", "rust-map"), ("rust slice windows", "rust-windows-and-chunks"), ("rust power function", "rust-pow")] {
            assert_eq!(voice(question).unwrap_or_default(), wanted, "{question}");
        }
    }

    /// Round 27: one question has many ways, and people write each of these into a search box.
    #[test]
    fn a_question_about_rust_is_read_in_its_plainest_form() {
        for (question, wanted) in [
            ("rust add item to vector", "rust-growing-list"),
            ("how to append to a vector in rust", "rust-growing-list"),
            ("rust convert string slice to int", "rust-atoi"),
            ("how to convert int to string in rust", "rust-sprintf"),
            ("rust round float to nearest int", "rust-float-to-int"),
            ("what is send trait in rust", "rust-send-and-sync"),
            ("rust break out of nested loop", "rust-nested-loops"),
            ("rust cannot move out of index", "rust-cannot-move-out-of"),
            ("how to sleep in rust", "rust-delay"),
            ("rust sleep 1 second", "rust-delay"),
            ("rust embassy pwm", "rust-embassy-crates"),
            ("rust analyzer not working vscode", "rust-rust-analyzer-does-not-work"),
            ("how to sort a vector of structs by field in rust", "rust-sorting-by-field"),
            ("rust print hex with leading zeros", "rust-print-in-hex"),
            ("rust implement trait for enum", "rust-trait-for-type-of-your-own"),
            ("how to loop through a vector with index in rust", "rust-loop-with-index"),
            ("rust for and while loop", "while"),
            ("rust do while", "rust-do-while"),
            // From the sealed lists six and seven, after they had been read.
            ("how to take user input in rust", "rust-serial-read"),
            ("convert u8 to char in rust", "rust-number-to-letter"),
            ("what is pub crate in rust", "rust-pub-crate"),
            ("rust pass by reference vs value", "rust-pass-by-reference"),
            ("rust import struct from another file", "rust-super-and-self"),
            ("rust analyzer not running", "rust-rust-analyzer-does-not-work"),
            ("rust write proc macro", "rust-procedural-macro"),
            ("rust borrow vs reference", "rust-borrow-or-reference"),
            ("rust comment with exclamation mark", "rust-doc-comments"),
            ("rust format string debug", "rust-debug-and-display"),
            // And from the matrix.
            ("rust string remove last character", "rust-changing-string"),
            ("rust vec remove by value", "rust-removing-from-list"),
            ("rust iterator last", "rust-asking-iterator"),
            ("rust struct with closure", "rust-closure-in-struct"),
            ("rust u32 to bytes", "rust-number-to-bytes"),
            ("rust is between", "rust-number-in-range"),
        ] {
            assert_eq!(voice(question).unwrap_or_default(), wanted, "{question}");
        }
        // The game, the metal, and what no word is said of.
        for question in ["how to clone hemp in rust", "can rust be removed from metal", "what does snowball mean in rust", "why is rust brown", "how do i add a relay to my vector", "rust it to number", "rust vs arduino", "when to use interrupts arduino", "rust code error"] {
            assert!(voice(question).is_none(), "{question}: {:?}", voice(question));
        }
        assert_eq!(plain_form("How do I convert a &str to an integer in Rust?"), ["convert", "string", "to", "int"]);
        assert_eq!(plain_form("rust vec push"), ["vec", "add"]);
    }

    #[test]
    fn a_program_in_another_language_is_brought_over() {
        for (question, wanted) in [
            ("How do I move this code from arduino to rust", "how-from-arduino"),
            ("how do i move my arduino code to rust", "how-from-arduino"),
            ("convert arduino to rust", "how-from-arduino"),
            ("is there a tool that converts arduino code to rust", "how-from-arduino"),
            ("how can I rewrite my arduino program in rust", "how-from-arduino"),
            ("how do I open an .ino file", "how-from-arduino"),
            ("can I upload Arduino code with Liyab", "how-from-arduino"),
            ("will my old arduino sketch work here", "how-from-arduino"),
            ("bring my old sketch to liyab", "how-from-arduino"),
            ("moving from arduino to rust", "arduino-sketch"),
            ("how do I move code from C++ to Rust", "c-vs-rust"),
            ("how do i move a program from python to rust", "python-vs-rust"),
        ] {
            assert_eq!(voice(question).unwrap_or_default(), wanted, "{question}");
        }
        for question in [
            "port an arduino library to rust",
            "how do I convert an int to a float in rust",
            "turn on an led, arduino code in rust",
            "how do I bring the pin to high",
            "how do I move a program to another board",
            "how do I upload a sketch to an arduino",
            "I am moving from Arduino to Rust and I don't know how to represent unsigned longs.",
        ] {
            assert_eq!(brought_over(question).map(|note| note.id.as_str()), None, "{question}");
        }
    }

    #[test]
    fn a_word_of_another_language_or_library_is_known_too() {
        for (question, wanted) in [
            ("python list in rust", "rust-growing-list"),
            ("list comprehension in rust", "rust-map-over-array"),
            ("len() in rust", "rust-length-of-array"),
            ("python print in rust", "format"),
            ("time.sleep in rust", "rust-delay"),
            ("micropython machine.Pin in rust", "rust-pinmode"),
            ("std::vector in rust", "vec"),
            ("namespace in rust", "modules"),
            ("size_t in rust", "rust-usize"),
            ("lambda in rust", "closures"),
            ("f32 to i32", "rust-float-to-int"),
            ("dht.readTemperature in rust", "wire-dht22"),
            ("LiquidCrystal_I2C", "wire-lcd-1602"),
            ("HAL_GPIO_WritePin in rust", "rust-digitalwrite"),
            ("delay in liyab", "rust-delay"),
        ] {
            assert_eq!(voice(question).unwrap_or_default(), wanted, "{question}");
        }
        for question in [
            "how do i test liyab",
            "is liyab a replacement for arduino",
            "how do i use the liyab interface",
            "show me a short program in rust",
            "is there any way to do this in rust",
            "python vs rust",
            "how do i open a file",
            "how do i wire the strip",
            "how do i filter the noise",
            "the program is doing nothing",
            "is this a pointer",
            "error code help",
            "list",
            "exit",
        ] {
            assert_eq!(voice(question), None, "{question}");
        }
    }

    #[test]
    fn a_form_of_rust_is_told_with_its_lines_or_by_its_note() {
        for (question, wanted) in [
            ("how do i use match in rust", "match"),
            ("match syntax", "match"),
            ("how do i write a for loop in rust", "for"),
            ("how to split a string", "rust-split-string"),
            ("2d array in rust", "rust-2d-array"),
            ("how do i reverse an array", "rust-reverse-array"),
            ("what is a struct in rust", "structs"),
            ("how do i convert an int to a string", "rust-sprintf"),
            ("hashmap", "rust-hashmap"),
            ("how to return two values from a function in rust", "rust-multiple-return-values"),
            ("let else", "rust-let-else"),
            ("when should i use a struct in rust", "structs"),
        ] {
            assert_eq!(voice(question).unwrap_or_default(), wanted, "{question}");
        }
        for question in [
            "why does my match need an underscore",
            "match",
            "map",
            "random",
            "how do i use a switch",
            "delay",
            "how do i copy my code",
            "is rust fast",
            "what is the difference between a struct and an enum in rust",
            "how do i print the temperature in rust",
            "test my board",
            "where is arduino used",
            "what is arduino used for",
            "how do i move the servo",
            "low",
            "",
        ] {
            assert_eq!(voice(question), None, "{question}");
        }
    }

    /// What a note says it answers is that note's, and a word gives way. A few such pairs are two good answers to one
    /// question. Many of them would be words that lead to the wrong note, as "free" did for "is Liyab free".
    #[test]
    fn a_word_gives_way_to_a_note_that_declares_the_question() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let mut given_up = Vec::new();
        let mut words_given_up = BTreeSet::new();
        for (owner, question) in crate::tutor::declared_texts().into_iter().filter(|(owner, _)| !owner.contains('/')) {
            let Some(word) = wanted(&question).filter(|word| belongs_to_another(&question, &word.note, &word.see)) else { continue };
            if let Some(note) = brought_over(&question) {
                assert_eq!(note.id, owner, "{question}");
                continue;
            }
            assert!(answer(&question, board).is_none(), "{question}");
            given_up.push(format!("{question}: {} and not {owner}", word.name));
            words_given_up.insert(word.name.as_str());
        }
        // Counted by words since Round 27: one note may declare a question in ten ways, and that is one word that gives way.
        assert!(words_given_up.len() * 4 <= words().len(), "{} given up, of {} words:\n{}", given_up.len(), words_given_up.len(), given_up.join("\n"));
    }

    /// "The Liyab libraries have no word for it yet" still stood with analogWrite when they had got one. Whoever adds a
    /// word to them finds here which sentences have to be read again.
    #[test]
    fn what_the_libraries_lack_is_read_again_when_they_grow() {
        let lacking: Vec<&str> = words().iter().filter(|word| word.say.contains("have no word")).map(|word| word.name.as_str()).collect();
        assert_eq!(lacking, ["attachInterrupt"]);
    }

    #[test]
    fn every_word_is_whole() {
        let mut ways = BTreeSet::new();
        let mut voices = BTreeSet::new();
        for word in words() {
            let name = &word.name;
            for way in std::iter::once(name.as_str()).chain(word.also.split('|')).filter(|way| !way.is_empty()) {
                assert!(!plain(way).is_empty() && ways.insert(plain(way)), "{way} is said of two words");
            }
            assert!(voices.insert(voice_of(word)), "{name}");
            if !word.answers_itself() {
                let leads = [answers::find(&word.note).is_some(), wires::parts().find(&word.part).is_some()];
                assert!(leads[0] != leads[1] && word.say.is_empty() && word.lines.is_empty(), "{name}: {}{}", word.note, word.part);
                assert!(word.see.iter().all(|id| answers::find(id).is_some()), "{name}: {:?}", word.see);
                continue;
            }
            assert!(word.say.len() < 340 && word.say.ends_with('.') && !word.say.contains([';', '\u{2014}', '(', '{', '`']), "{name}: {}", word.say);
            assert!(!word.lines.is_empty() && !word.lines.contains(['\t', '\u{2014}']), "{name}");
            assert!(!word.see.is_empty() && word.see.iter().all(|id| answers::find(id).is_some()), "{name}: {:?}", word.see);
        }
        assert!(words().len() >= 240);
    }
}
