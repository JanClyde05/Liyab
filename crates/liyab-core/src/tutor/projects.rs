//! Round 22: what somebody wants to make.
//!
//! "How do I make a fish feeder?" A student begins with the thing and not with its parts, and no note is about a thing. Of
//! 190 such questions she answered 23, and "how do I make a scale" with the note on bringing a number to another range.
//! `answers/projects.toml` has some ninety of them, each with its wires and a whole small program, in the form that
//! `wires.rs` shows.

use super::wires::{is_in, plain, shown, title_of, Part, Table};
use super::*;

/// What people make.
pub(super) fn projects() -> &'static Table {
    static READ: OnceLock<Table> = OnceLock::new();
    READ.get_or_init(|| Table::read("projects.toml", include_str!("../../answers/projects.toml")))
}

/// Words of somebody who wants to make a thing.
const MAKES: &str = "make makes making made build builds building built create creates creating design designs designing develop develops developing \
    invent construct assemble program programming code coding project projects diy prototype homemade";
const WANTS: &str = "want wanna need wish";
/// Words that may stand beside the thing, and change nothing in what it is.
const BESIDE: &str = "how do i we you can could would should will to a an the my our your this that it is are be of for from with using use in on at by and please \
    help me us show tell give get let lets like go going try start begin about idea ideas plan plans step steps guide tutorial instructions what which where \
    system systems machine \
    parts components materials things stuff list sketch example examples lines circuit schematic diagram wiring wire connect one some own simple small \
    little mini basic cheap easy easiest easily quick fast first new nice cool fun good best real working complete full smart digital electronic electronics \
    automatic automated homemade school class thesis capstone final year semester student students kid kids beginner beginners friend home \
    rust liyab embedded arduino uno nano mega microcontroller microcontrollers mcu board boards based powered module modules \
    esp esp32 esp8266 c3 s3 c6 s2 devkit wroom supermini super zero pico rp2040 raspberry pi stm32 bluepill blackpill nodemcu \
    iot ble kit kits model models explanation demo online \
    gumawa gawa ng ang po paano ako";
/// Words of somebody whose thing is there and does not do what it should.
const TROUBLE: &str = "not dont doesnt wont cant cannot never wrong error errors fail fails failed problem problems broken stuck stops stopped crash crashes \
    crashed burn burned smells hot slow why";

/// Round 27: the words beside a project without the parts that it is made of: "a calculator using a keypad and an LCD" is a calculator.
fn without_its_parts(project: &Part, mut rest: Vec<String>) -> Vec<String> {
    // One display does as well as another.
    const DISPLAYS: [&str; 4] = ["OLED display", "LCD 1602", "TM1637", "TFT display"];
    while let Some((part, left, _)) = wires::parts().named_in(&rest) {
        let is_a_display = DISPLAYS.contains(&part.name.as_str());
        if project.is_made_with(&[part.name.as_str()]).or_else(|| is_a_display.then(|| project.is_made_with(&DISPLAYS)).flatten()).is_none() {
            break;
        }
        rest = left;
    }
    rest
}

/// The thing a question wants to make, and nothing beside it.
fn wanted(question: &str) -> Option<&'static Part> {
    if question.len() > 160 || question.contains(['`', '{', '(', '=', ';']) {
        return None;
    }
    let (project, rest, _) = projects().named_in(&plain(question))?;
    let rest = without_its_parts(project, rest);
    let asks = rest.iter().any(|word| is_in(word, MAKES) || is_in(word, WANTS));
    let holds = |word: &String| [MAKES, WANTS, BESIDE].iter().any(|list| is_in(word, list));
    (asks && rest.iter().all(holds)).then_some(project)
}

/// The card of a project, when a question asks how to make it and for nothing else.
pub(super) fn answer(question: &str, chosen: &Board) -> Option<Answer> {
    wanted(question).map(|project| shown(project, question, chosen))
}

/// The card of a project where no note is sure: its name alone, or "a robot arm with six servos that writes".
pub(super) fn of_the_project(question: &str, chosen: &Board) -> Option<Answer> {
    if question.len() > 200 || question.contains(['`', '{', '(', '=', ';']) {
        return None;
    }
    let words = plain(question);
    let (project, rest, _) = projects().named_in(&words)?;
    let rest = without_its_parts(project, rest);
    let says = |list: &str| rest.iter().any(|word| is_in(word, list));
    let is_named_alone = rest.iter().all(|word| is_in(word, BESIDE)) && !says("what which where is are");
    // "A robot arm with six servos" is a robot arm, and a "game controller" is no game: the word behind a name may make
    // another thing of it.
    let behind = projects().word_behind(&words, project);
    let is_itself = behind.is_none_or(|word| [MAKES, WANTS, BESIDE, GOES_ON].iter().any(|list| is_in(word, list)));
    // "Scale a raw ADC code with 2 V" is an order, and no kitchen scale.
    let is_an_order = words.len() > 2 && words[0] == "scale";
    // "Creating a timer using a real time clock" makes the timer, and the clock is what it is made with.
    let is_a_means = words.windows(2).any(|pair| pair[0] == "time" && pair[1] == "clock") && says("using with") && !is_named_alone;
    ((is_named_alone || (says(MAKES) && is_itself)) && !says(TROUBLE) && !is_an_order && !is_a_means).then(|| shown(project, question, chosen))
}

/// Words that go on after a thing without making another one of it.
const GOES_ON: &str = "that who when while if without inside outside under over near around then so because but not no if than as at through via where \
    controlled connected";

/// The note for somebody who has nothing to make yet: "thesis ideas for ece", "I need a project for my class".
pub(super) fn wants_an_idea(question: &str) -> Option<&'static Note> {
    let words = plain(question);
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    let asks = says("idea ideas suggest suggestion suggestions recommend topic topics title titles") || (says("need want give any") && says("project projects thesis capstone"));
    let is_about_one = says("project projects thesis capstone research build make");
    if words.len() > 16 || !asks || !is_about_one || says(TROUBLE) {
        return None;
    }
    answers::find(if says("thesis capstone research final dissertation engineering") { "thesis-ideas" } else { "project-ideas" })
}

/// Round 25: projects that have one of these parts in them, those of the fewest parts first.
pub(super) fn ideas_with(names: &[&str]) -> Option<Answer> {
    let mut found: Vec<(usize, &Part)> = projects().cards.iter().filter_map(|card| Some((card.is_made_with(names)?, card))).collect();
    found.sort_by_key(|(size, _)| *size);
    let rows: Vec<(String, String)> = found.into_iter().take(4).map(|(_, card)| (title_of(card), format!("how do I make a {}", card.name))).collect();
    (!rows.is_empty()).then(|| Answer { related: rows, ..begun("What people build with it", "projects-with-it").in_the_manner(Manner::Idea) })
}

/// "What can I build with a servo", "projects with an ultrasonic sensor", and as it is typed into a search box, "esp32 rfid project".
pub(super) fn wants_ideas_with_a_part(question: &str) -> Option<Answer> {
    let words = plain(question);
    let says = |list: &str| words.iter().any(|word| is_in(word, list));
    let asks = says("what") && says("can could should") && says("build make create do") || says("project projects idea ideas");
    let (part, rest, _) = wires::parts().named_in(&words)?;
    let is_beside = |word: &String| is_in(word, BESIDE) || is_in(word, MAKES) || is_in(word, WANTS) || is_in(word, "do any with use uses");
    let is_typed_short = words.last().is_some_and(|word| is_in(word, "project projects idea ideas"));
    if words.len() > 14 || !asks || !(is_typed_short || says("with using use uses for")) || says(TROUBLE) || !rest.iter().all(is_beside) {
        return None;
    }
    ideas_with(&[part.name.as_str()])
}

/// Things that are made of electronics, whatever they are.
const THINGS: &str = "robot robots bot machine machines device devices gadget gadgets system systems detector detectors sensor sensors controller controllers \
    monitor monitors alarm alarms meter meters counter counters tracker trackers dispenser feeder opener light lights lamp lamps clock timer game games toy \
    toys car vehicle automatic automated smart electronic electronics digital wireless remote iot wearable instrument circuit \
    esp32 arduino pico board led leds motor motors display";

/// Whether somebody wants to make a thing that no card and no note is about: "how do I make a machine that folds shirts".
pub(super) fn is_a_wish(question: &str) -> bool {
    const TO_MAKE: &str = "make making build building create creating design designing develop developing invent";
    let words = plain(question);
    let makes = words.iter().position(|word| is_in(word, TO_MAKE));
    let names_one = |at: usize| words[at + 1..].iter().take(3).any(|word| is_in(word, "a an my own"));
    words.len() <= 25
        && makes.is_some_and(|at| at <= 6 && names_one(at))
        && words.iter().any(|word| is_in(word, THINGS))
        && !words.iter().any(|word| is_in(word, TROUBLE))
        // "Design and debug a custom I2C master and slave" is about a bus and a program, and no thing that is built.
        && !words.iter().any(|word| is_in(word, "i2c spi uart protocol driver library debug slave master class"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(board: &str, question: &str) -> Option<Answer> {
        answer(question, boards::find(board).unwrap())
    }

    fn voice(question: &str) -> Option<String> {
        on("esp32-c3-supermini", question).and_then(|answer| answer.voice).map(|voice| voice.trim_start_matches("ask/project-").to_string())
    }

    #[test]
    fn who_wants_to_make_a_thing_gets_its_wires_and_a_program() {
        for (question, wanted) in [
            ("How do I make a robot?", "robot"),
            ("how to build a line follower robot with arduino", "line-follower-robot"),
            ("i want to make a fish feeder", "pet-feeder"),
            ("how do i make a scale", "kitchen-scale"),
            ("automatic plant watering system project", "plant-watering-system"),
            ("diy weather station esp32", "weather-station"),
            ("code for a digital clock", "clock"),
            ("I need a parking sensor", "parking-sensor"),
            ("help me build a smart trash bin", "smart-trash-can"),
            ("can you make a snake game", "snake-game"),
            ("how can i make a simple game", "reaction-game"),
            ("what do i need to make a drone", "drone"),
        ] {
            assert_eq!(voice(question).as_deref(), Some(wanted), "{question}");
        }
        for question in [
            "what is a robot",
            "why does my robot not move",
            "how does a drone work",
            "robot",
            "how do i make a variable",
            "how do i make a robot arm that writes letters",
            "how do i make the clock faster",
            "make the light blink",
            "game",
        ] {
            assert_eq!(voice(question), None, "{question}");
        }
    }

    #[test]
    fn the_card_of_a_project_leads_to_its_parts() {
        let feeder = on("esp32-c3-supermini", "how do i make a fish feeder").unwrap();
        assert_eq!(feeder.title, "A project: pet feeder");
        assert!(feeder.put && feeder.more.contains("Servo::new(PIN_A)") && feeder.pins.contains(&"GPIO5"), "{feeder:?}");
        let (label, asks) = &feeder.related[0];
        assert_eq!((label.as_str(), asks.as_str()), ("Servo: wires and code", "how do I connect a servo"));
        for project in &projects().cards {
            let told = shown(project, "", boards::find("pico").unwrap());
            for (label, asks) in told.related.iter().filter(|(label, asks)| label != asks) {
                let part = wires::answer(asks, boards::find("pico").unwrap()).unwrap_or_else(|| panic!("{asks}"));
                assert_eq!(&part.title, label, "{}", project.name);
            }
            assert!(told.related.len() <= 7, "{}: {:?}", project.name, told.related);
        }
    }

    #[test]
    fn a_name_alone_or_a_longer_wish_is_enough_where_no_note_is_sure() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        for (question, name) in [
            ("weather station", "weather station"),
            ("how do i make a robot arm that writes letters", "robot arm"),
            ("i want to build a drone that follows me", "drone"),
            ("smart parking system using esp32", "smart parking system"),
            ("how do i build a lift with three floors", "elevator"),
        ] {
            assert_eq!(of_the_project(question, board).map(|told| told.title), Some(format!("A project: {name}")), "{question}");
        }
        for question in [
            "what is a robot",
            "my robot does not move how do i make it go",
            "is a drone hard",
            "which clock is best",
            "how do i make a game controller",
            "how do i make my robot faster",
            "make a treasure chest that makes a sound when i lift the top",
            "Creating a timer using a Real Time Clock with start and stop times",
        ] {
            assert!(of_the_project(question, board).is_none(), "{question}");
        }
        for (question, note) in [
            ("thesis ideas for ece", Some("thesis-ideas")),
            ("I need a project for my embedded class", Some("project-ideas")),
            ("suggest something to build with an esp32", Some("project-ideas")),
            ("my project does not work any ideas", None),
            ("how do i build my project", None),
        ] {
            assert_eq!(wants_an_idea(question).map(|note| note.id.as_str()), note, "{question}");
        }
        assert!(is_a_wish("how do i make a machine that folds shirts"));
        assert!(is_a_wish("I want to build my own electronic thing for the garden"));
        assert!(!is_a_wish("how do i make pancakes") && !is_a_wish("how do i make a pizza") && !is_a_wish("make the light blink"));
    }

    /// What a note says it answers is that note's. A project may take such a question only where it goes on to that note.
    #[test]
    fn no_project_takes_what_a_note_answers() {
        let taken: Vec<String> = crate::tutor::declared_texts()
            .into_iter()
            .filter(|(owner, _)| !owner.contains('/'))
            .filter_map(|(owner, question)| {
                let project = wanted(&question)?;
                (!project.see.contains(&owner)).then(|| format!("{question}: {} and not {owner}", project.name))
            })
            .collect();
        assert!(taken.is_empty(), "{} taken:\n{}", taken.len(), taken.join("\n"));
    }

    #[test]
    fn every_project_is_whole() {
        projects().check();
        assert!(projects().cards.len() >= 80);
        // A project and a part never share a name that is asked for in the same way.
        for project in &projects().cards {
            assert!(wires::parts().find(&project.name).is_none(), "{}", project.name);
        }
    }
}
