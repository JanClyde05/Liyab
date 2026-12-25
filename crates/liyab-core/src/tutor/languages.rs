//! Round 21: a question in a language she does not read.
//!
//! Her notes and the encoder are English, and the words of Tagalog and Bisaya are put into English before
//! anything looks at them (`taglish`). A question in Spanish or Indonesian went through all the same: "calor"
//! was read as "color", "kabel" as "label", and she offered notes for words nobody had written. People who
//! write like that asked one in forty of the questions that were gathered on 25 December 2026. So she says
//! which language it looks like and that she does not read it yet, asks for a few English words, and offers
//! what the names in the question lead to: "servo" and "GPIO5" are the same everywhere.

use super::words_of;

/// Words that hold a sentence together in each language. None of them is English, a word of a program, or
/// shared with Tagalog or Bisaya, as "para" and "pero" are.
const LANGUAGES: &[(&str, &str)] = &[
    (
        "Spanish",
        "que qu\u{e9} como c\u{f3}mo porque por los las una esta este esto puedo puede se del cual cu\u{e1}l cuando d\u{f3}nde donde hago hacer poner pongo funciona enciende mucho tengo quiero necesito entre sobre desde muy m\u{e1}s mas est\u{e1} hay mis cuantos cuanto usar conectar prende dice sale tambi\u{e9}n",
    ),
    (
        "Portuguese",
        "que como n\u{e3}o nao uma isso esta este posso pode meu minha qual quando onde fazer porque coloco funciona acende muito tenho quero preciso entre sobre voc\u{ea} voce est\u{e1} s\u{e3}o sao ligar usar aparece placa",
    ),
    (
        "French",
        "comment pourquoi les une est cette mon ma je peux puis pas avec quel quelle quand o\u{f9} faire mettre dans sur qui sont il elle vous mes des du veux marche",
    ),
    (
        "German",
        "wie warum der das ein eine ist kann ich mein meine nicht mit welche welcher welches wann wo machen und zu dem den geht wird zeigt auf nichts habe brauche immer kein keine muss",
    ),
    (
        "Italian",
        "come perch\u{e9} perche il lo gli una questo questa posso mio mia non con quale quando dove fare sono della del che funziona accende",
    ),
    (
        "Indonesian",
        "bagaimana kenapa apa apakah yang dari saya bisa ini itu tidak dengan cara untuk adalah atau kalau gimana gak nggak bagian belum sudah harus boleh lampu sekali dimana mana berapa",
    ),
    ("Dutch", "hoe waarom het een niet mijn welke wanneer waar maken deze dit kan ik wat zijn naar geen"),
    ("Turkish", "nas\u{131}l nasil neden bir bu ile nerede hangi yap\u{131}l\u{131}r de\u{11f}il degil ben i\u{e7}in icin ne"),
    ("Vietnamese", "l\u{e0}m l\u{e0} kh\u{f4}ng t\u{1ea1}i sao c\u{e1}ch \u{111}\u{1ec3} c\u{f3} c\u{1ee7}a t\u{f4}i c\u{e1}i n\u{e0}o"),
];

/// Small English words. A sentence that has as many of them is read as English.
const ENGLISH: &str = "the is are how what why when where which who my me i you it its to a an in on of for and or not no do does did can could should if with this that from at be have has get use make put but there here";

/// Where the letters of other alphabets stand among all the characters there are.
const LETTERS: &[(&str, std::ops::Range<u32>)] = &[
    ("Japanese", 0x3040..0x3100),
    ("Korean", 0xac00..0xd7b0),
    ("Chinese", 0x4e00..0xa000),
    ("Russian", 0x0400..0x0500),
    ("Arabic", 0x0600..0x0700),
    ("Hindi", 0x0900..0x0980),
    ("Thai", 0x0e00..0x0e80),
    ("Greek", 0x0370..0x0400),
];

/// What a question is written in when more than a third of its letters are not of the Latin alphabet.
fn by_its_letters(question: &str) -> Option<&'static str> {
    let letters: Vec<u32> = question.chars().filter(|letter| letter.is_alphabetic()).map(u32::from).collect();
    let many = |of: &std::ops::Range<u32>| letters.iter().filter(|letter| of.contains(letter)).count();
    LETTERS.iter().find(|(_, of)| many(of) * 3 > letters.len()).map(|(name, _)| *name)
}

/// The language a question looks like, when it is one she does not read: it has two of the small words of
/// that language at the least, and more of them than of English.
pub(super) fn not_read(question: &str) -> Option<&'static str> {
    if let Some(name) = by_its_letters(question) {
        return Some(name);
    }
    if super::taglish::is_taglish(question) {
        return None;
    }
    let lowered = question.to_lowercase();
    let mut words: Vec<&str> = lowered.split(|letter: char| !letter.is_alphabetic()).filter(|word| !word.is_empty()).collect();
    words.sort_unstable();
    words.dedup();
    let many = |known: &str| known.split_ascii_whitespace().filter(|known| words.binary_search(known).is_ok()).count();
    let english = many(ENGLISH);
    let mut best: Option<(&'static str, usize)> = None;
    for (name, known) in LANGUAGES {
        let count = many(known);
        if count >= 2 && count > english && best.is_none_or(|(_, most)| count > most) {
            best = Some((name, count));
        }
    }
    best.map(|(name, _)| name)
}

/// What is the same in every language: the names of parts and of things in a program, as her notes write
/// them. The words of the other language go, and nothing is put right.
pub(super) fn names_in(question: &str, model: &super::Model) -> String {
    let small = |word: &str| LANGUAGES.iter().any(|(_, known)| known.split_ascii_whitespace().any(|known| known == word));
    let named: Vec<String> = words_of(question)
        .into_iter()
        .filter(|word| !small(word) && model.weights.contains_key(&super::stem(word)))
        .collect();
    named.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_in_another_language_is_known_as_one() {
        for (question, name) in [
            ("como puedo conectar el servo a la placa", "Spanish"),
            ("\u{bf}por qu\u{e9} no funciona el led?", "Spanish"),
            ("Kenapa lampu tidak kedip blinky", "Indonesian"),
            ("bagaimana cara pakai sensor ini", "Indonesian"),
            ("warum geht die LED nicht an", "German"),
            ("comment je peux allumer la led", "French"),
            ("como fa\u{e7}o para n\u{e3}o travar o loop da minha placa", "Portuguese"),
            ("\u{043a}\u{0430}\u{043a} \u{043f}\u{043e}\u{0434}\u{043a}\u{043b}\u{044e}\u{0447}\u{0438}\u{0442}\u{044c} \u{0441}\u{0435}\u{0440}\u{0432}\u{043e}", "Russian"),
            ("LED\u{304c}\u{5149}\u{3089}\u{306a}\u{3044}\u{306e}\u{306f}\u{306a}\u{305c}", "Japanese"),
        ] {
            assert_eq!(not_read(question), Some(name), "{question}");
        }
    }

    #[test]
    fn english_taglish_and_lines_of_a_program_are_not_taken_for_another() {
        for question in [
            "how do I connect a servo",
            "es este pin the right one for this",
            "what does the word come before a semicolon mean",
            "bakit hindi gumana ang led ko",
            "unsaon pag-connect ang servo",
            "let mut led = board.led;",
            "error: cannot find value `una` in this scope",
            "die temperature sensor of the rp2040",
            "ini file",
            "do i need a para for that",
            "pwm",
        ] {
            assert_eq!(not_read(question), None, "{question}");
        }
        let names = names_in("como puedo conectar el servo a la placa con wifi", super::super::model());
        assert_eq!(names, "servo wifi");
        // Every title of a note, and every question a note declares.
        for note in crate::answers::all() {
            for said in note.points.iter().chain([&note.title]) {
                assert_eq!(not_read(said), None, "{said}");
            }
        }
    }
}
