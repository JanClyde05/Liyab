//! What a part is, how it works and what it needs: "how does a servo work", "is a DHT11 digital or analog", "what can I use
//! instead of a relay", "how much current does a buzzer take".
//!
//! Round 25, 28 December 2026. Every class asks these. The notes say how a part is used, and "how does a servo work" got the words
//! of its library. What stands in `answers/about-parts.toml` is one entry for each part: a few sentences on how it does it, which she
//! says, and its kind, supply, current and use, which are drawn as a small table.

use super::wires::{is_in, is_it, plain, Part};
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
    /// What it looks like, for who has a box of parts and no names (Round 26).
    looks: String,
    /// Round 28: how many legs or wires it has, and which. Nothing where the board of one maker has others than that of the next.
    #[serde(default)]
    pins: String,
    /// Round 28: how long it lasts.
    #[serde(default)]
    lasts: String,
    /// Round 28: how exact it is, for what measures or moves.
    #[serde(default)]
    exact: String,
    /// What can stand in its place, by the names of the parts.
    #[serde(default)]
    instead: String,
    /// How somebody finds out whether it works (Round 27).
    #[serde(default)]
    test: String,
    /// How people write it, for what has no wires of its own: a resistor, a diode (Round 27).
    #[serde(default)]
    names: String,
}

impl About {
    /// How long it lasts. A sensor without a word on it has nothing that moves or wears.
    fn lasting(&self) -> &str {
        const FOR_YEARS: &str = "for years: nothing in it moves or wears off. Water and a wrong voltage end it sooner";
        if self.lasts.is_empty() && self.kind.starts_with("Input") { FOR_YEARS } else { &self.lasts }
    }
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
    /// Round 26: "what is an RGB LED", "what does a sound sensor do", "what does an MPU6050 measure".
    What,
    Works,
    Kind,
    Supply,
    Current,
    Use,
    Instead,
    /// "What does a flame sensor look like".
    Looks,
    /// Round 28: "how many pins does a potentiometer have", "how many wires in a hall effect sensor".
    Pins,
    /// Round 28: "how long do stepper motors last", "how often should a pH probe be replaced".
    Lasts,
    /// Round 28: "how accurate are rotary encoders", "are TDS meters accurate".
    Exact,
    /// "How much does a servo cost": no shop is known here, and the note says so.
    Cost,
    /// Round 27: "how to test a relay with a multimeter", "how do I know if my PIR sensor is working".
    Test,
    /// "Relay module not working", and no word of what it does: whether it works at all is the first thing to find out.
    Fails,
}

/// Words that say nothing more about it.
const BESIDE: &str = "a an the is are it its of in on to for and or do does did can could please me my i we you what whats how why which when explain tell show about \
    exactly really basically simply simple words actually inside with by from at real life dfrobot adafruit grove esp32 esp esp8266 arduino uno nano pico raspberry pi stm32 board project again circuit circuits \
    sensor sensors module modules motor motors switch system panel unit part device component 5v 12v 3v 3 5 12 volt volts electronics off step";
/// What a part does by itself: "how does a DC motor rotate", "how does a PIR sensor detect motion".
const ITS_DEEDS: &str = "rotate rotates spin spins turn turns move moves detect detects measure measures sense senses produce produces generate generates make makes convert \
    converts amplify amplifies know knows tell tells see sees hear hears feel feels count counts store stores receive receives send sends read reads display displays \
    show shows lock locks open opens switch switches create creates work works determine determines find finds hold holds";
/// And what it does that with.
const ITS_THINGS: &str = "motion movement distance moisture temperature humidity water rain rainfall gas smoke fire flame light color colors colour sound noise electricity energy \
    current voltage power signal signals weight heat speed position angle magnet magnets magnetism card cards finger fingers fingerprint fingerprints text number numbers letters \
    direction heartbeat pulse objects object people obstacles data time";

/// Round 27: what a question about a test is made of, besides the part.
const TRIES: &str = "test tests testing tested check checks checking know tell diagnose";
const BESIDE_A_TRY: &str = "test tests testing tested check checks checking know tell diagnose see find out whether if working works work good bad broken damaged faulty dead \
    defective burnt burned blown alive okay ok fine not multimeter multimeters meter digital analog dmm ohmmeter tester oscilloscope scope battery batteries 9v 1 9 power supply controller \
    driver program still properly correctly small old new own resistance continuity voltage ohms ohm without using use needed quick quickly easy easily first connected before led light \
    wire wires pin pins two three four 2 4 output way ways soil sun water real life";
/// And what somebody writes who only knows that it does not work.
const BESIDE_A_FAULT: &str = "not working work works charging charge new fully doesnt dont isnt wont cant doesn broken stopped responding respond detecting detect reading read turning turn moving move spinning \
    lighting fix fixing repair problem problems issue issues troubleshooting troubleshoot wrong dead at all anymore any more still always suddenly no response smooth smoothly jerky jittery noisy \
    weak slow values value changing change constant stuck pairing pair connect connecting connected communicating sending receiving detected found showing output signal data go goes gone going \
    bad fail fails failed wear wears worn repaired fixed replaced be long last get damaged easily often time failure failures symptoms symptom modes mode cause causes happens properly correctly";

/// What legs are called, and what may stand beside them in a question for their number.
const LEGS: &str = "pin pins leg legs wire wires terminal terminals lead leads contact contacts connection connections";
const BESIDE_LEGS: &str = "many number pin pins leg legs wire wires terminal terminals lead leads contact contacts connection connections have has got come comes there need needs \
    pinout pinouts polarity connect connecting wiring solder correctly breadboard diagram configuration layout out smd electrolytic electrolitico polarized polarised ceramic plus minus positive negative long short side anode cathode";

/// Which of them it is, when the question asks for that and for nothing else.
fn wanted(rest: &[String]) -> Option<Wanted> {
    let says = |list: &str| rest.iter().any(|word| is_in(word, list));
    let line = format!(" {} ", rest.join(" "));
    let has = |ways: &[&str]| ways.iter().any(|way| line.contains(way));
    let only = |list: &str| rest.iter().all(|word| is_in(word, BESIDE) || is_in(word, list));
    // What has no card, a diode or a capacitor, is asked for its wires with these words too.
    let is_a_pinout = says("pinout pinouts polarity connect connecting wire wiring solder") && !says("many") || has(&[" pin diagram ", " pin configuration ", " pin layout ", " pin out "]);
    if (is_a_pinout || has(&[" how many "]) || has(&[" number of "])) && (is_a_pinout || says(LEGS)) && only(BESIDE_LEGS) {
        return Some(Wanted::Pins);
    }
    if says("accurate accuracy exact precise precision reliable reliability") && only("accurate accuracy exact precise precision reliable reliability good trust meter meters reading readings measurement measurements very") {
        return Some(Wanted::Exact);
    }
    // "How long does the battery last" is a calculation, and "how long should I wait" asks for a pause.
    let is_of_time = has(&[" how long "]) && says("last lasts live lives") || says("lifespan lifetime durability") || has(&[" life span ", " life expectancy "]) || has(&[" how often ", " when "]) && says("replace replaced")
        || has(&[" how many "]) && says("cycles");
    if is_of_time && only("long last lasts live lives lifespan lifetime durability span expectancy often replace replaced be should must have has before years hours cycles need needs old new typical average usually charge charging many") {
        return Some(Wanted::Lasts);
    }
    if says(TRIES) && !says("why code sketch library version type which") && only(BESIDE_A_TRY) {
        return Some(Wanted::Test);
    }
    let is_worn = has(&[" go bad ", " goes bad ", " going bad ", " wear out ", " wears out ", " be repaired ", " be fixed ", " fail ", " fails ", " get damaged ", " failure ", " symptoms "]);
    let is_a_fault = line.contains(" not ") && says("working work responding detecting reading turning moving spinning lighting smooth smoothly changing charging charge pairing connecting communicating sending receiving showing")
        || says("doesnt dont isnt wont stopped broken dead troubleshooting troubleshoot problem problems issue issues");
    if (is_worn || is_a_fault && !says("how")) && !says("with after when if and or make code library") && only(BESIDE_A_FAULT) {
        return Some(Wanted::Fails);
    }
    // Round 27: "vibration motor 3.7 v" and nothing more: whether that voltage suits it.
    let is_a_voltage = |word: &String| matches!(word.as_str(), "v" | "volt" | "volts" | "voltage") || word.trim_end_matches('v').bytes().all(|letter| letter.is_ascii_digit());
    if !rest.is_empty() && rest.iter().all(is_a_voltage) && rest.iter().any(|word| word.ends_with('v') || word.starts_with("volt")) {
        return Some(Wanted::Supply);
    }
    // "How do I make it work" and "why does it not work" ask for something else.
    let of_mine = says("make get not dont doesnt wont stop stopped stops fix i my together");
    // Round 27: "vibration motor and working", "relay working": so a school asks for how it works.
    if says("working") && !of_mine && !says("is if") && only("working principle construction diagram types") {
        return Some(Wanted::Works);
    }
    let asks_how = says("how principle principles works") || (says("inside") && says("what whats"));
    if asks_how && says("work works working function functions functioning operate operates principle principles inside") && !of_mine && only("work works working function functions functioning operate operates principle principles diagram animation explained drawing picture video pdf") {
        return Some(Wanted::Works);
    }
    if says("cost costs price prices") && only("cost costs price prices much") || line.contains(" how much is ") && only("much") {
        return Some(Wanted::Cost);
    }
    // Round 26: "what does a flame sensor look like", "how does a potentiometer look".
    if says("look looks appearance") && !of_mine && only("look looks like appearance") {
        return Some(Wanted::Looks);
    }
    // "How does a DC motor rotate", "how does a solar panel make electricity", and "how does a PIR sensor", left off there.
    let of_itself = has(&[" how does ", " how do "]) && !of_mine;
    if of_itself && rest.iter().all(|word| is_in(word, BESIDE) || is_in(word, ITS_DEEDS) || is_in(word, ITS_THINGS)) {
        return Some(Wanted::Works);
    }
    if says("digital analog analogue input output inputs outputs actuator") && only("digital analog analogue input output inputs outputs device devices sensor actuator signal type kind part component give gives send sends pin") {
        return Some(Wanted::Kind);
    }
    if (says("voltage volts volt supply") || says("power") && says("requirement requirements")) && !of_mine && only("requirement requirements voltage voltages volts volt supply many much need needs needed require requires use uses operating working take takes run runs power") {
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
    // "What does a sound sensor do" and "the purpose of a relay" want to know what it is. "What is a relay for" has a note of its own.
    if (has(&[" what does ", " what do "]) && says("do does") || says("purpose")) && !of_mine && only("do does purpose") {
        return Some(Wanted::What);
    }
    // Round 28: "uses of a diode in daily life", "transistor example in real life".
    let is_of_life = has(&[" real life ", " daily life ", " everyday life ", " daily use "]) && says("use used uses example examples application applications where") || has(&[" uses of ", " applications of "]);
    let is_what_for = says("use used uses purpose function application applications role do does good") && says("what whats why where");
    if (is_what_for || is_of_life) && !of_mine && only("use used uses purpose function application applications role good need needed real life circuit robotics robot robots car cars \
            aquarium home house industry industrial electronics projects everyday daily computer computers phone phones medical agriculture farming physics chemistry biology school science primarily mainly mostly example examples") {
        return Some(Wanted::Use);
    }
    // What it is, what it does and what it measures: how it does that says what it is, and the table below what it is good for.
    if says("what whats define definition meaning introduction") && !says("for") && !of_mine && only("called define definition meaning mean means introduction intro brief description describe overview electronic electrical detect detects measure measures sense senses") {
        return Some(Wanted::What);
    }
    None
}

/// A thing without wires of its own that a question names, and the words that are left: "how does a diode work".
fn named_without_a_card(words: &[String]) -> Option<(&'static About, Vec<String>)> {
    static NAMES: OnceLock<Vec<(Vec<String>, &'static About)>> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        let named = entries().iter().filter(|about| !about.names.is_empty());
        let mut names: Vec<_> = named.flat_map(|about| about.names.split('|').map(move |name| (plain(name), about))).collect();
        names.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
        names
    });
    names.iter().find_map(|(name, about)| {
        let from = words.windows(name.len()).position(|window| window.iter().zip(name).all(|(said, word)| is_it(said, word)))?;
        let rest = words[..from].iter().chain(&words[from + name.len()..]).cloned().collect();
        Some((*about, rest))
    })
}

/// The part that some words name, what stands in the book about it, and the words that are left.
fn named(words: &[String]) -> Option<(Option<&'static Part>, &'static About, Vec<String>)> {
    // "A NEMA 17 stepper motor" is the motor, though its name stands on the card of the driver.
    if let Some(at) = words.iter().position(|word| word.starts_with("nema")).filter(|_| words.iter().any(|word| is_in(word, "motor motors stepper"))) {
        let is_its_size = |word: &String| is_in(word, "17 23 14 11 8 34");
        let rest: Vec<String> = words.iter().enumerate().filter(|(place, word)| *place != at && !(*place == at + 1 && is_its_size(word))).map(|(_, word)| word.clone()).collect();
        if let Some(found) = named(&rest) {
            return Some(found);
        }
    }
    let card = wires::parts().named_in(words).and_then(|(part, rest, _)| Some((Some(part), entries().iter().find(|about| about.of == part.name)?, rest)));
    // "How to test a diode" names no part with a card, and "how to test an LED with a resistor" names one first. A "buck boost
    // converter" is more than the boost converter in its name.
    let bare = named_without_a_card(words).map(|(about, rest)| (None, about, rest));
    let is_longer = matches!((&card, &bare), (Some((_, _, beside_card)), Some((_, _, beside_bare))) if beside_bare.len() < beside_card.len());
    if is_longer { bare } else { card.or(bare) }
}

/// The part a question names, what stands in the book about it, and what is wanted. What has no wires has no part.
fn asked(question: &str) -> Option<(Option<&'static Part>, &'static About, Wanted)> {
    let words = plain(question);
    // "What about a stepper" asks of it what was asked of another part before.
    if words.len() > 16 || words.windows(2).any(|pair| pair[0] == "what" && pair[1] == "about") {
        return None;
    }
    let (part, about, rest) = named(&words)?;
    let wanted = wanted(&rest)?;
    // "How does a servo motor work, and what is a stepper" names two. A test may be made with an LED or a battery.
    let is_another = |other: &Part| part.is_none_or(|part| other.name != part.name);
    if wanted != Wanted::Test && wires::parts().named_in(&rest).is_some_and(|(other, ..)| is_another(other)) {
        return None;
    }
    Some((part, about, wanted))
}

/// What it is, how it works, and what kind it is: nothing else she knows says that. Where a note declares that it answers "what is RFID",
/// it does.
pub(super) fn answer(question: &str) -> Option<Answer> {
    asked(question)
        .filter(|(part, about, wanted)| match wanted {
            Wanted::What => !syntax::belongs_to_another(question, "", &[]),
            Wanted::Test => !about.test.is_empty() && !syntax::belongs_to_another(question, "", &[]),
            Wanted::Works | Wanted::Kind => part.is_some() || !syntax::belongs_to_another(question, "", &[]),
            Wanted::Pins | Wanted::Lasts => is_told(*part, about, *wanted, question) && !syntax::belongs_to_another(question, "", &[]),
            _ => false,
        })
        .map(|(part, about, wanted)| told(part, about, wanted))
}

/// Round 27: "how does a capacitor work" is asked of the part, and `terms` says only what the word means.
pub(super) fn how_it_works(question: &str) -> Option<Answer> {
    asked(question).filter(|(.., wanted)| *wanted == Wanted::Works).and_then(|_| answer(question))
}

/// What it needs, what it is for and what can stand in its place, where no note is sure.
pub(super) fn more(question: &str) -> Option<Answer> {
    let (part, about, wanted) = asked(question)?;
    if wanted == Wanted::Cost {
        return answers::find("project-cost").map(note_answer);
    }
    (!matches!(wanted, Wanted::Test | Wanted::Fails) && is_told(part, about, wanted, question)).then(|| told(part, about, wanted))
}

/// Whether the book has a word on it: how many pins, and how long it lasts, stand there only for some. "How long does an 18650 last"
/// asks for how long a board runs on it, and that is a calculation.
fn is_told(part: Option<&'static Part>, about: &About, wanted: Wanted, question: &str) -> bool {
    // What has a card shows its pins with the wires, and the card is taken for "DHT22 pinout" and "how to connect it".
    const OF_THE_CARD: &str = "pinout pinouts diagram configuration layout out connect connecting wire wiring solder polarity";
    match wanted {
        Wanted::Pins => !about.pins.is_empty() && !(part.is_some() && plain(question).iter().any(|word| is_in(word, OF_THE_CARD))),
        Wanted::Exact => !about.exact.is_empty(),
        Wanted::Lasts => {
            let words = plain(question);
            let is_of_years = words.iter().any(|word| is_in(word, "lifespan lifetime span expectancy cycles years replace replaced"));
            !about.lasting().is_empty() && (!about.of.contains("battery") || is_of_years)
        }
        _ => true,
    }
}

/// Round 27: "relay module not working" says no more than that. Where no note comes near, how to find out whether it works is her
/// best guess, for that is the first thing to know.
pub(super) fn at_a_fault(question: &str) -> Option<Answer> {
    let (part, about, _) = asked(question).filter(|(_, about, wanted)| *wanted == Wanted::Fails && !about.test.is_empty())?;
    Some(Answer { guess: true, ..told(part, about, Wanted::Test) })
}

/// Round 27: "how do surface EMG sensors work", "a4988 direction pin not working": a part, what is wanted of it, and a word or two that
/// she has nothing on. What she knows of the part is a guess then.
pub(super) fn near_by(question: &str) -> Option<Answer> {
    let words = plain(question);
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    // "How to test a water pump without removing it" asks for the same test.
    let in_its_place = words.windows(2).any(|pair| pair[0] == "without" && is_in(&pair[1], "removing taking"));
    if !(3..=12).contains(&words.len()) || says("vs versus or and make made my code sketch library if when after") || says("without") && !in_its_place {
        return None;
    }
    let (part, about, rest) = named(&words)?;
    let unknown = |list: &str| rest.iter().filter(|word| !is_in(word, BESIDE) && !is_in(word, list)).count();
    // These make another thing of it: a piezoelectric force sensor works otherwise than one of two films, and an optical pH sensor has no
    // bulb of glass.
    const ANOTHER_KIND: &str = "pneumatic hydraulic piezo piezoelectric optical ultrasonic sonic capacitive inductive magnetic laser radar vane wire infrared thermal digital analog wireless bluetooth industrial inline electronic \
        mechanical nuclear chemical fiber";
    let is_a_fault = says("not doesnt dont isnt wont") && says("working work responding detecting reading turning moving spinning lighting connecting charging charge") && !says("how what which");
    let is_another_kind = rest.iter().any(|word| is_in(word, ANOTHER_KIND));
    let wanted = if says("how") && says("does do") && says("work works") && !is_another_kind && (1..=2).contains(&unknown("work works working")) {
        Wanted::Works
    } else if says("how") && says("test check") && !about.test.is_empty() && (1..=2).contains(&unknown(BESIDE_A_TRY)) {
        Wanted::Test
    } else if is_a_fault && !about.test.is_empty() && (1..=2).contains(&unknown(BESIDE_A_FAULT)) {
        Wanted::Test
    } else {
        return None;
    };
    // "How does the servo work with the ultrasonic sensor" asks about both of them.
    let names_another = wires::parts().named_in(&rest).is_some_and(|(other, ..)| part.is_none_or(|part| other.name != part.name));
    if names_another && wanted != Wanted::Test {
        return None;
    }
    Some(Answer { guess: true, ..told(part, about, wanted) })
}

fn told(part: Option<&'static Part>, about: &'static About, wanted: Wanted) -> Answer {
    let name = part.map_or_else(|| first_large(&about.of), wires::name_of);
    let others: Vec<&'static Part> = about.instead.split('|').filter_map(|name| wires::parts().find(name)).collect();
    let instead = others.iter().map(|other| other.name.as_str()).collect::<Vec<_>>().join(", ");
    let mut rows = vec![
        (Wanted::Kind, facts::Row::plain("Kind", &about.kind)),
        (Wanted::Supply, facts::Row::plain("Supply", &about.supply)),
        (Wanted::Current, facts::Row::plain("Current", &about.current)),
        (Wanted::Pins, facts::Row::plain("Pins", &about.pins)),
        (Wanted::Use, facts::Row::plain("Good for", &about.used)),
        (Wanted::Exact, facts::Row::plain("Exact to", &about.exact)),
        (Wanted::Looks, facts::Row::plain("Looks like", &about.looks)),
        // That a sensor simply goes on is told to who asks, and to nobody else.
        (Wanted::Lasts, facts::Row::plain("Lasts", if wanted == Wanted::Lasts { about.lasting() } else { &about.lasts })),
    ];
    // Not every part has a word on its pins, and few a word on how long they last.
    rows.retain(|(_, row)| !row.value.is_empty());
    if !instead.is_empty() {
        rows.push((Wanted::Instead, facts::Row::plain("Instead", instead)));
    }
    // What was asked for stands first.
    let first = if wanted == Wanted::What { Wanted::Use } else { wanted };
    rows.sort_by_key(|(of, _)| *of != first);
    let mut related: Vec<(String, String)> = part.map(|part| (wires::title_of(part), part.asked_for())).into_iter().collect();
    match (wanted, part) {
        (Wanted::Works, Some(part)) => related.extend(next::rows_of(&part.name, 2)),
        (Wanted::What, Some(part)) => related.extend(part.see.iter().filter_map(|id| answers::find(id)).take(2).map(|note| (note.title.clone(), note.title.clone()))),
        (Wanted::Works | Wanted::What, None) => {}
        _ => related.push((about.title.clone(), format!("how does {} work", article_and_name(about)))),
    }
    // How it is tested stands beside how it works, and what goes wrong with a sensor beside the test.
    if matches!(wanted, Wanted::Works | Wanted::What) && !about.test.is_empty() {
        related.push((title_of_the_test(about), format!("how do I test {}", article_and_name(about))));
    } else if wanted == Wanted::Test {
        related.extend(["sensor-ok", "multimeter"].iter().filter_map(|id| answers::find(id)).take(1).map(|note| (note.title.clone(), note.title.clone())));
    }
    if wanted == Wanted::Instead {
        related = others.iter().map(|other| (wires::title_of(other), other.asked_for())).collect();
    }
    let answer = match wanted {
        Wanted::Works => Answer::new(&about.title, &about.works).said_as(voice_of(about)),
        Wanted::What => Answer::new(name, &about.works).said_as(voice_of(about)),
        Wanted::Test => Answer::new(title_of_the_test(about), &about.test).said_as(voice_of_the_test(about)),
        Wanted::Instead if others.is_empty() => begun(format!("In the place of {}", article_and_name(about)), "no-other-part"),
        Wanted::Instead => begun(format!("In the place of {}", article_and_name(about)), "another-part"),
        _ => begun(format!("{name}, in short"), "part-facts"),
    };
    Answer { rows: rows.into_iter().map(|(_, row)| row).collect(), related, lesson: part.and_then(|part| part.lesson.as_deref()), ..answer.in_the_manner(Manner::Wire) }
}

/// "A servo", "an LED": the title has it already.
fn article_and_name(about: &About) -> &str {
    about.title.strip_prefix("How ").and_then(|rest| rest.strip_suffix(" works")).unwrap_or(&about.of)
}

/// "Does a relay module work?": over the test.
fn title_of_the_test(about: &About) -> String {
    format!("Testing {}", article_and_name(about))
}

/// "Resistor", for a thing that has no card with its name.
fn first_large(name: &str) -> String {
    let mut letters = name.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

fn voice_of(about: &About) -> String {
    format!("ask/works-{}", plain(&about.of).join("-"))
}

fn voice_of_the_test(about: &About) -> String {
    format!("ask/test-{}", plain(&about.of).join("-"))
}

/// Everything she says here, for the recorder: the name of each recording and its words.
pub(super) fn spoken() -> impl Iterator<Item = (String, String)> {
    let tested = entries().iter().filter(|about| !about.test.is_empty());
    entries().iter().map(|about| (voice_of(about), about.works.clone())).chain(tested.map(|about| (voice_of_the_test(about), about.test.clone())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_is_of_a_part_and_is_whole() {
        let mut seen = BTreeSet::new();
        for about in entries() {
            assert!(wires::parts().find(&about.of).is_some() == about.names.is_empty() && seen.insert(voice_of(about)), "{}", about.of);
            assert!((60..=340).contains(&about.works.len()) && about.works.ends_with('.') && !about.works.contains(['{', '}', ';', '(']), "{}: {}", about.of, about.works.len());
            if let Some(part) = wires::parts().find(&about.of) {
                assert_eq!(about.title, format!("How {} {} works", part.article(), part.name));
            } else {
                let article = if about.of.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
                assert_eq!(about.title, format!("How {article} {} works", about.of));
            }
            let test = &about.test;
            assert!(test.is_empty() || (60..=339).contains(&test.chars().count()) && test.ends_with('.') && !test.contains(['{', '}', ';', '(']), "{}: {}", about.of, test.len());
            assert!(about.title.len() <= 44, "{}", about.title);
            for value in [&about.kind, &about.supply, &about.current, &about.used, &about.looks] {
                assert!((2..=70).contains(&value.len()), "{}: {value}", about.of);
            }
            for value in [&about.pins, &about.lasts, &about.exact].into_iter().filter(|value| !value.is_empty()) {
                assert!((1..=130).contains(&value.len()) && !value.ends_with('.') && !value.contains([';', '{', '\u{2014}']), "{}: {value}", about.of);
            }
            for other in about.instead.split('|').filter(|other| !other.is_empty()) {
                assert!(other != about.of && wires::parts().find(other).is_some(), "{}: {other}", about.of);
            }
        }
        assert!(entries().len() > 100);
    }

    #[test]
    fn a_word_that_is_not_known_makes_it_a_guess() {
        for (question, title) in [
            ("how do surface emg sensors work", "How an EMG sensor works"),
            ("how does a turbidity sensor work in a dishwasher", "How a turbidity sensor works"),
            ("a4988 direction pin not working", "Testing an A4988"),
            ("how to test ebike hall sensor with multimeter", "Testing a hall sensor"),
        ] {
            let answer = near_by(question).unwrap_or_else(|| panic!("{question}"));
            assert!(answer.guess && answer.title == title, "{question}: {}", answer.title);
        }
        for question in ["how does a servo work", "how does wifi work in the mountains", "how does the servo work with the ultrasonic sensor", "why does my sensor light not turn off", "how do piezoelectric force sensors work"] {
            assert!(near_by(question).is_none(), "{question}: {:?}", near_by(question).map(|answer| answer.title));
        }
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
            ("how much does a color sensor cost", "TCS34725", Wanted::Cost),
            ("how much is a servo", "servo", Wanted::Cost),
            ("what does a flame sensor look like", "flame sensor", Wanted::Looks),
            ("how does a potentiometer look like", "potentiometer", Wanted::Looks),
            ("what is a rgb led", "RGB LED", Wanted::What),
            ("what does a sound sensor do", "sound sensor", Wanted::What),
            ("what does an ultrasonic sensor measure", "HC-SR04", Wanted::What),
            ("how does a dc motor rotate", "DC motor", Wanted::Works),
            ("how does a pir sensor detect motion", "PIR sensor", Wanted::Works),
            ("how does a 5v relay module work", "relay module", Wanted::Works),
            ("how does a push button switch work", "button", Wanted::Works),
            ("how does a solar panel produce electricity", "solar panel", Wanted::Works),
            // Round 28: how many legs, how long, and where one meets it.
            ("how many pins does a potentiometer have", "potentiometer", Wanted::Pins),
            ("how many wires in a hall effect sensor", "hall sensor", Wanted::Pins),
            ("how many terminals does a thermistor have", "thermistor", Wanted::Pins),
            ("how many pins does rgb led have", "RGB LED", Wanted::Pins),
            ("electrolytic capacitor pinout", "capacitor", Wanted::Pins),
            ("diode pinout smd", "diode", Wanted::Pins),
            ("how to wire a diode", "diode", Wanted::Pins),
            ("how long do stepper motors last", "stepper motor", Wanted::Lasts),
            ("how long does a relay module last", "relay module", Wanted::Lasts),
            ("how long do flame sensors last", "flame sensor", Wanted::Lasts),
            ("how many cycles does an 18650 battery have", "18650 battery", Wanted::Lasts),
            ("how often should ph probes be replaced", "pH sensor", Wanted::Lasts),
            ("how accurate are rotary encoders", "rotary encoder", Wanted::Exact),
            ("are tds meters accurate", "TDS sensor", Wanted::Exact),
            ("uses of a diode in daily life", "diode", Wanted::Use),
            ("transistor example in real life", "transistor", Wanted::Use),
            // Round 27: as people type it into a search box.
            ("how to test relay module", "relay module", Wanted::Test),
            ("how do i know if my pir sensor is working", "PIR sensor", Wanted::Test),
            ("how to test dc motor with 9v battery", "DC motor", Wanted::Test),
            ("how to test servo motor without arduino", "servo", Wanted::Test),
            ("how to check if ds18b20 is working", "DS18B20", Wanted::Test),
            ("how to test transistor with led", "transistor", Wanted::Test),
            ("how to check load cell resistance", "HX711", Wanted::Test),
            ("how to test a diode with a multimeter", "diode", Wanted::Test),
            ("how does a capacitor work", "capacitor", Wanted::Works),
            ("how does a schottky diode work", "diode", Wanted::Works),
            ("relay module not working", "relay module", Wanted::Fails),
            ("why is my keypad not working", "keypad", Wanted::Fails),
            ("why does my dht11 not work", "DHT22", Wanted::Fails),
            ("stepper motor not smooth", "stepper motor", Wanted::Fails),
            ("do hall sensors go bad", "hall sensor", Wanted::Fails),
            ("mpu6050 values not changing", "MPU6050", Wanted::Fails),
            ("how does a peltier module work", "Peltier module", Wanted::Works),
            ("vibration motor and working", "vibration motor", Wanted::Works),
            ("vibration motor 3.7 v", "vibration motor", Wanted::Supply),
            ("how to test nema 17 stepper motor with multimeter", "stepper motor", Wanted::Test),
            ("sim800l power requirements", "SIM800L", Wanted::Supply),
            ("how to test a switch without a multimeter", "switch", Wanted::Test),
            ("how does buck boost work", "buck-boost converter", Wanted::Works),
        ] {
            let found = asked(question).map(|(_, about, wanted)| (about.of.as_str(), wanted));
            assert_eq!(found, Some((part, wanted)), "{question}");
        }
        for question in [
            "how do i make my servo work",
            "how do i use a servo",
            "which pin is the output of the pir sensor connected to",
            "how do i turn on an led",
            "how does wifi work",
            "how does the servo work with the ultrasonic sensor",
            "what is wrong with my servo",
            "how do i detect motion with a pir sensor",
            "how do i measure the distance with an ultrasonic sensor",
            "what is the pin of the relay",
            "arduino code to test ultrasonic sensor",
            "what does the verify button do",
            "how do i know why my servo is not working",
            "relay not working after the motor starts",
        ] {
            assert!(asked(question).is_none(), "{question}: {:?}", asked(question).map(|(_, _, wanted)| wanted));
        }
    }
}
