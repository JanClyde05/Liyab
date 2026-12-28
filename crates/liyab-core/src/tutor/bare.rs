//! Round 22: a message with no thing in it.
//!
//! "Fix my code", "explain this", "not working", "why red": among the questions that are asked most, and the first words
//! of somebody who is stuck. None of them names a thing, so no note can be found by them: "explain this" had led to
//! the note on `self`, which other languages call `this`. What is meant lies in front of both of them. It is the error
//! of the last Verify when there is one, and otherwise the sketch that is open.

use super::*;

/// Words that hold such a message together and say nothing by themselves.
const EMPTY: &str = "i you we he she it this that these those my mine the your our me us him her them am is are was were be been \
    a an and or but so if to in on at of for with from about by up out here there now still again always just only really \
    please pls plz can could will would shall should may do does did done doing have has had having got get gets getting \
    give gives gave giving keep keeps let make makes made see look looks show shows tell tells say says said know think mean means \
    need want try tried trying lia rust code codes coding program programs sketch project file script app text word words \
    line lines thing things something anything everything one some any all much many lot lots little bit very too also \
    why what how when where who which ok okay hey hi thanks thank";

/// Words that tell of trouble with what is written.
const TROUBLE: &str = "error errors bug bugs bugged buggy problem problems issue issues mistake mistakes wrong broken broke bad \
    red underline underlined fix fixed fixing fixes repair repaired mend solve solved correct corrected debug fail fails \
    failed failing failure help helping stuck explain explained explaining understand complain complains complaining";

/// Words that tell of trouble only with a "not" beside them: "my code does not work".
const UNDONE: &str = "work works worked working run runs running compile compiles compiled compiling build builds built building go goes";
const NOT: &str = "not no never nothing neither without";

/// What people write in one word, in full. "Don't" has lost its mark by then.
const SHORT: &[(&str, &[&str])] = &[
    ("whats", &["what", "is"]), ("im", &["i", "am"]), ("ive", &["i", "have"]), ("its", &["it", "is"]), ("thats", &["that", "is"]),
    ("hows", &["how", "is"]), ("dont", &["do", "not"]), ("doesnt", &["does", "not"]), ("didnt", &["did", "not"]),
    ("wont", &["will", "not"]), ("cant", &["can", "not"]), ("cannot", &["can", "not"]), ("isnt", &["is", "not"]), ("u", &["you"]),
];

fn is_in(word: &str, list: &str) -> bool {
    list.split_ascii_whitespace().any(|known| known == word)
}

/// The words of a message, with the short ones in full.
fn read(question: &str) -> Vec<String> {
    words_of(&question.replace(['\'', '\u{2019}'], ""))
        .into_iter()
        .flat_map(|word| match SHORT.iter().find(|(short, _)| *short == word) {
            Some((_, full)) => full.iter().map(|one| (*one).to_string()).collect(),
            None => vec![word],
        })
        .collect()
}

/// Whether a question is about the error that is open: it tells of trouble, and names nothing the trouble is with.
/// "What is an error" asks for the word, and "how do I fix my sensor" names a thing.
pub(super) fn is_about_the_error(question: &str) -> bool {
    let words = read(question);
    let any = |list: &str| words.iter().any(|word| is_in(word, list));
    let holds = |word: &String| [EMPTY, TROUBLE, UNDONE, NOT].iter().any(|list| is_in(word, list));
    if words.is_empty() || words.len() > 14 || !words.iter().all(holds) {
        return false;
    }
    let asks_for_a_word = matches!(words.as_slice(), [first, second, third, ..]
        if first == "what" && is_in(second, "is are does do") && is_in(third, "a an error errors bug bugs"));
    !asks_for_a_word && (any(TROUBLE) || (any(UNDONE) && any(NOT)) || matches!(in_full(question), Some(THE_SKETCH | STUCK)))
}

/// The question that is asked of the sketch that is open.
pub(super) const THE_SKETCH: &str = "explain my sketch";
/// And the one of somebody who does not know how to go on.
const STUCK: &str = "it does not work";

/// Messages of a word or two, and the question each stands for. "This" is what the person looks at, and that is the sketch.
const WHOLE: &[(&str, &str)] = &[
    (
        "explain|explain this|explain it|explain that|explain to me|explain this to me|explain it to me|can you explain|can you explain this|\
         can you explain it|what is this|what is that|what is it|what is this for|what does this do|what does it do|what is happening|\
         what is happening here|what is going on|what is going on here|what does this mean|what does it mean|can you explain my code|\
         can you explain my sketch|can you explain my program|can you explain the code|walk me through my code|walk me through my sketch|\
         walk me through it|explain my code line by line|explain my sketch line by line|what is my code doing|tell me what my code does|\
         tell me what my sketch does|explain my code step by step",
        THE_SKETCH,
    ),
    (
        "not working|does not work|it not work|it not working|no work|will not work|still not working|still does not work|broken|it broke|\
         it is broken|what now|now what|what is wrong|what is the problem|what do i do now|what do i do|what should i do|\
         what to do",
        STUCK,
    ),
    (
        "i am new here|i am new|i am new to this|new here|i am a beginner|beginner|beginner here|i am a newbie|newbie|newbie here|\
         first time here|this is my first time|i know nothing|i do not know anything|teach me|teach me something|teach me code|teach me coding|\
         teach me programming|teach me to code|teach me how to code|teach me to program|can you teach me|can you teach me to code|\
         can you teach me programming|will you teach me|i want to learn",
        "How to learn this",
    ),
    (
        "teach me rust|teach me embedded rust|can you teach me rust|can you teach me embedded rust|teach me about rust|teach me the basics|\
         teach me rust programming|i want to learn rust|i want to learn embedded rust",
        "How to begin with Rust",
    ),
    (
        "start|begin|let us start|let us begin|lets start|lets begin|where to start|where to begin|how to begin|how do i begin|what first|\
         what do i do first|what should i do first|what is first|first step|first steps|the first step",
        "From the box to the first light",
    ),
    (
        "how do i use this app|how to use this app|how do i use the app|how does the app work|what can i do here|how do i use liyab|\
         how does liyab work|show me the app|how do i use this program|how to use this",
        "What the parts of the window are for",
    ),
    ("what is this app|what is this program for|what does this app do|what is this app for", "What Liyab is"),
    (
        "give me a project|give me a project idea|give me an idea|give me ideas|give me project ideas|project ideas|project idea|projects|ideas|\
         any ideas|any project ideas|what can i build|what can i make|what can i do with this|what should i build|what should i make|what to build|\
         what to make|what project can i make|what project should i make|suggest a project|suggest me a project|suggest projects|\
         i need a project|i need an idea|i need a project idea|easy projects|easy project|simple projects|simple project|beginner projects|\
         beginner project|cool projects|cool project ideas|projects for beginners|show me projects",
        "Ideas for a first project",
    ),
    (
        "thesis|thesis ideas|thesis idea|thesis topic|thesis topics|thesis title|thesis titles|capstone|capstone ideas|capstone idea|capstone topic|\
         give me a thesis topic|give me a thesis title|give me thesis ideas|suggest a thesis|suggest a thesis title|suggest a thesis topic|\
         i need a thesis|i need a thesis topic|i need a thesis title|i need a thesis idea|i need a capstone project",
        "Ideas for a thesis",
    ),
];

/// The question a whole message of bare words stands for. Nothing when it says more than that.
pub(super) fn in_full(question: &str) -> Option<&'static str> {
    let words = read(question);
    if words.is_empty() || words.len() > 8 {
        return None;
    }
    let said = words.iter().filter(|word| !is_in(word, "please pls plz lia po")).map(String::as_str).collect::<Vec<_>>().join(" ");
    WHOLE.iter().find(|(ways, _)| ways.split('|').any(|way| way == said)).map(|&(_, full)| full)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trouble_without_a_thing_is_about_the_error_that_is_open() {
        for asked in [
            "fix my code please", "fix this", "can you fix my code for me", "my code is broken", "my code does not work", "it doesn't work",
            "why is it red", "why red line", "i have an error", "error", "help me with my code", "what is wrong", "how do i fix the error",
            "why won't it compile", "explain this", "what does this mean", "what is this error", "it says error", "i don't understand the error",
        ] {
            assert!(is_about_the_error(asked), "{asked}");
        }
        for asked in [
            "fix my sensor", "how do i run my code", "what is an error", "what does error mean", "how do i use pwm", "why is my led red", "how to write code",
            "my screen is broken", "what is rust", "how do i handle errors with result", "how do i print a line", "the button does not work", "",
        ] {
            assert!(!is_about_the_error(asked), "{asked}");
        }
    }

    #[test]
    fn a_bare_word_or_two_stands_for_a_question() {
        for (said, full) in [
            ("explain this", Some(THE_SKETCH)),
            ("Explain this please", Some(THE_SKETCH)),
            ("what's this?", Some(THE_SKETCH)),
            ("not working", Some("it does not work")),
            ("What now?", Some("it does not work")),
            ("I'm new here", Some("How to learn this")),
            ("Teach me!", Some("How to learn this")),
            ("teach me Rust please", Some("How to begin with Rust")),
            ("where to start?", Some("From the box to the first light")),
            ("give me a project", Some("Ideas for a first project")),
            ("what is this error", None),
            ("explain ownership", None),
            ("what is that blue light", None),
        ] {
            assert_eq!(in_full(said), full, "{said}");
        }
        // What a message stands for is one of the two questions, or the title of a note.
        for (ways, full) in WHOLE {
            assert!([THE_SKETCH, STUCK].contains(full) || answers::all().iter().any(|note| note.title == *full), "{full}");
            for way in ways.split('|') {
                assert_eq!(in_full(way), Some(*full), "{way}");
            }
        }
    }

    /// What a note says it answers is that note's.
    #[test]
    fn no_message_here_belongs_to_another_note() {
        let taken: Vec<String> = crate::tutor::declared_texts()
            .into_iter()
            .filter_map(|(owner, question)| {
                let full = in_full(&question)?;
                let leads_to = match full {
                    THE_SKETCH => return (!owner.contains('/')).then(|| format!("{question}: the sketch and not {owner}")),
                    STUCK => "what-do-you-see",
                    title => answers::all().iter().find(|note| note.title == title)?.id.as_str(),
                };
                (leads_to != owner).then(|| format!("{question}: {leads_to} and not {owner}"))
            })
            .collect();
        assert!(taken.is_empty(), "{} taken:\n{}", taken.len(), taken.join("\n"));
    }
}
