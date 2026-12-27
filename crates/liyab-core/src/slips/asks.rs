//! A word asked of a thing that does not have it: `relay.on()`, `word.length()`, `climate.temp`,
//! `Servo::attach(...)`.
//!
//! "No method named `on` found for struct `Pin`" is right, and helps nobody who does not know what
//! it is called here. What is meant is mostly clear from the word and the kind of thing together.
//! Then the line can be written with the word that is used here, and otherwise the words say what
//! the thing does have.

mod plain;

use super::calls::{self, Asked};
use super::kinds::{
    brackets_missing, inner, is_readable, name_for, short, sort_of, still_inside, thing_of, truth_in, unquoted,
    whole_of, Sort,
};
use super::names::{how_it_is_made, makers_of, making, plan_and_thing, proposed_name, proposes_a_similar_one};
use super::sketch::{
    arguments, bracket_around, bracketed, is_a_name, is_one_piece, places_of, set_in_of, titled, value_before,
};
use super::things::{in_a_row, lesson_of, BUTTONS, LIGHTS};
use super::*;
use crate::kit_guide::{handle, Kind};
use crate::project::KIT_LIBRARIES;
use crate::suggest;

/// Words from elsewhere, how the same is written here with `@` for what stood in the brackets,
/// and what it is called here.
type Names = &'static [(&'static [&'static str], &'static str, &'static str)];

/// The pins of the chips' own crates.
const OF_AN_OUTPUT: Names = &[
    (&["on", "high", "turn_on", "setHigh"], "set_high()", "set_high"),
    (&["off", "low", "turn_off", "setLow"], "set_low()", "set_low"),
    (&["flip", "invert"], "toggle()", "toggle"),
    (&["is_pressed", "pressed"], "is_low()", "is_low"),
    (&["read", "value", "get"], "is_high()", "is_high"),
];
const SAME_HERE: &str = "The same, by its name here.";
const NAMED_ABOVE: &str = "The pin gets its name once, above the loop.";
const LIT_BY_A_LOW_PIN: &str = "The light on many boards is lit by a low pin. There `set_low()` turns it on.";

pub(super) fn found(slip: &Slip) -> Option<Found> {
    if let Some(found) = pins::asked_of_the_plan(slip) {
        return Some(found);
    }
    let asks = Question::of(slip)?;
    // Each looks for one kind of thing that is asked, and the first that finds its own speaks.
    let rules: [&dyn Fn() -> Option<Found>; 18] = [
        &|| asks.set_with_a_sign(),
        &|| asks.brackets(),
        &|| asks.nothing_to_unwrap(),
        &|| asks.may_be_missing(),
        &|| asks.gives_nothing(),
        &|| asks.a_function(),
        &|| asks.a_line(),
        &|| asks.a_number(),
        &|| asks.a_truth(),
        &|| asks.a_list(),
        &|| asks.a_text(),
        &|| asks.tenths(),
        &|| asks.the_board(),
        &|| asks.a_part(),
        &|| asks.a_reading(),
        &|| asks.the_chip(),
        &|| asks.an_own_type(),
        &|| asks.nearly(),
    ];
    rules.iter().find_map(|rule| rule())
}

/// `board.digital_write(5, HIGH)`: the compiler stops at `HIGH`, and the slip is the call
/// around it.
pub(super) fn handed_to_the_board(slip: &Slip) -> Option<Found> {
    let bare = slip.bare();
    let ('(', open) = bracket_around(&bare, slip.column)? else {
        return None;
    };
    let board = slip.board()?;
    let before = cut(&bare, 1, open);
    let is_asked = |word: &&str| before.ends_with(&format!("{board}.{word}"));
    let word = ["digital_write", "digitalWrite"].into_iter().find(is_asked)?;
    let column = open - word.chars().count();
    let from = column - 1 - board.chars().count();
    // Not `my_board.digital_write(...)` when the board is called `board`.
    if !places_of(&bare, &board).contains(&from) {
        return None;
    }
    let mark = Mark {
        line: slip.line,
        column,
        end_line: slip.line,
        end_column: open,
        label: String::new(),
        primary: true,
        source: slip.source.to_string(),
    };
    let there = slip.at(&mark);
    let question = Question {
        slip: &there,
        word: word.to_string(),
        kind: "Board",
        of: board,
        from,
        asked: asked_here(word, &there.behind()),
    };
    question.a_pin_by_its_name()
}

fn known_as(names: Names, word: &str, inside: &str) -> Option<(String, &'static str)> {
    let fits = |here: &str| here.contains('@') != inside.is_empty();
    let (_, here, name) = names
        .iter()
        .find(|(there, here, _)| there.contains(&word) && fits(here))?;
    Some((here.replace('@', inside), *name))
}

/// The words with "`turn_on` is called `on` here" above them.
fn called(help: Help, there: &str, here: &str) -> Help {
    Help {
        title: titled(format!("`{there}` is called `{here}` here"), help.title),
        ..help
    }
}

/// What a part does have, for a word it does not.
fn words_of(part: &'static str, word: &str) -> Help {
    const MOST: usize = 240;
    let mut names = String::new();
    for known in kit_guide::part(part).map_or(&[][..], |part| part.words.as_slice()) {
        let name = match known.kind {
            Kind::Does => format!("`{}()`", known.name),
            Kind::Holds => format!("`{}`", known.name),
            _ => continue,
        };
        if names.len() + name.len() > MOST {
            break;
        }
        if !names.is_empty() {
            names.push_str(", ");
        }
        names.push_str(&name);
    }
    let general = words::NO_SUCH_WORD;
    Help {
        title: titled(format!("`{part}` has no word `{word}`"), general.title),
        means: if names.is_empty() {
            general.means
        } else {
            kept(format!("These are the words it has: {names}."))
        },
        lesson: Some(lesson_of(part)),
        ..general
    }
}

/// The word with what stands in its brackets, also behind a type: `parse::<i32>()`.
fn asked_here(word: &str, behind: &str) -> Asked {
    let alone = Asked {
        word: word.to_string(),
        inside: None,
        long: 1 + word.chars().count(),
    };
    let Some(typed) = behind.strip_prefix("::<") else {
        return Asked::of(&format!(".{word}{behind}")).unwrap_or(alone);
    };
    let mut open = 1;
    let closes = |letter: char| {
        match letter {
            '<' => open += 1,
            '>' => open -= 1,
            _ => {}
        }
        open == 0
    };
    let Some(end) = typed.find(closes) else {
        return alone;
    };
    let rest = &typed[end + 1..];
    let Some((inside, taken)) = bracketed(rest).filter(|_| rest.starts_with('(')) else {
        return alone;
    };
    Asked {
        long: alone.long + 3 + typed[..=end].chars().count() + taken,
        inside: Some(inside),
        ..alone
    }
}

/// A value and the call behind its last dot: `board.led` and `on()`.
fn last_call(value: &str) -> Option<(&str, &str)> {
    if value.contains('"') || !value.ends_with(')') {
        return None;
    }
    let mut open = 0;
    let at = value.char_indices().rev().find_map(|(at, letter)| {
        match letter {
            ')' | ']' => open += 1,
            '(' | '[' => open -= 1,
            '.' if open == 0 => return Some(at),
            _ => {}
        }
        None
    })?;
    Some((&value[..at], &value[at + 1..]))
}

/// Whether the libraries have this word standing alone, and it takes as many values.
fn stands_alone_with(word: &str, handed: usize) -> bool {
    kit_guide::named(word)
        .iter()
        .any(|known| known.kind == Kind::Alone && calls::takes(known) == handed)
}

/// What a part or a reading holds under this name, as its own line says it: `Tenths`.
fn held_by(part: &str, word: &str) -> Option<&'static str> {
    let known = kit_guide::named(word)
        .into_iter()
        .find(|known| known.owner == part && known.kind == Kind::Holds)?;
    known.written.split_once(": ").map(|(_, kind)| kind)
}

/// Red, green and blue of a color by its name.
pub(super) fn color_of(word: &str) -> Option<&'static str> {
    Some(match word {
        "red" => "255, 0, 0",
        "green" => "0, 255, 0",
        "blue" => "0, 0, 255",
        "white" => "255, 255, 255",
        "yellow" => "255, 255, 0",
        "purple" | "magenta" | "pink" => "255, 0, 255",
        "cyan" => "0, 255, 255",
        "orange" => "255, 128, 0",
        _ => return None,
    })
}

/// A word, and what it is asked of.
struct Question<'s, 'a> {
    slip: &'s Slip<'a>,
    /// The word as it stands in the sketch.
    word: String,
    /// The type it is asked of, as the compiler writes it.
    kind: &'a str,
    /// What stands before the dot, and the column it begins in.
    of: String,
    from: usize,
    /// The word with what stands in its brackets.
    asked: Asked,
}

impl<'s, 'a> Question<'s, 'a> {
    fn of(slip: &'s Slip<'a>) -> Option<Self> {
        // Without its line there is nothing to read.
        if slip.line == 0 || slip.column < 2 || slip.source.trim().is_empty() {
            return None;
        }
        let in_the_label = slip
            .label
            .split_once("found in `")
            .and_then(|(_, rest)| rest.strip_suffix('`'));
        let is_named_first = matches!(slip.code, "E0560" | "E0608" | "E0610") || slip.has("is not an iterator");
        let kind = in_the_label.unwrap_or_else(|| slip.name(usize::from(!is_named_first)));
        let before = slip.before();
        let joint = if before.ends_with("::") {
            slip.column - 2
        } else if before.ends_with('.') {
            slip.column - 1
        } else {
            slip.column
        };
        // `line[0]`: the mark is the bracket itself.
        let hangs_on_something = joint < slip.column || slip.code == "E0608";
        let from = if hangs_on_something {
            value_before(&slip.bare(), joint).unwrap_or(joint)
        } else {
            slip.column
        };
        let word = slip.marked();
        Some(Question {
            kind,
            of: cut(slip.source, from, joint),
            from,
            asked: asked_here(&word, &slip.behind()),
            word,
            slip,
        })
    }

    /// The column behind the word and its brackets.
    fn end(&self) -> usize {
        self.slip.column - 1 + self.asked.long
    }

    fn behind(&self) -> String {
        cut(self.slip.source, self.end(), usize::MAX)
    }

    fn inside(&self) -> &str {
        self.asked.inside.as_deref().unwrap_or("").trim()
    }

    fn handed(&self) -> Vec<String> {
        arguments(self.inside())
    }

    fn is_asked_of_the_type(&self) -> bool {
        self.slip.before().ends_with("::")
    }

    fn part(&self) -> Option<&'static str> {
        thing_of(self.slip, self.kind)
    }

    fn over(&self, from: usize, to: usize, put: impl Into<String>) -> Change {
        self.slip.sheet.change(self.slip.line, from, to, put)
    }

    fn word_anew(&self, put: impl Into<String>) -> Change {
        self.over(self.slip.column, self.end(), put)
    }

    fn anew(&self, put: impl Into<String>) -> Change {
        self.over(self.from, self.end(), put)
    }

    fn taken_out(&self) -> Change {
        self.over(self.slip.column - 1, self.end(), "")
    }

    /// Whether the line holds this question, up to a column, and nothing else.
    fn is_alone_until(&self, to: usize) -> bool {
        let bare = self.slip.bare();
        cut(&bare, 1, self.from).trim().is_empty() && cut(&bare, to, usize::MAX).trim() == ";"
    }

    fn is_the_whole_line(&self) -> bool {
        self.is_alone_until(self.end())
    }

    /// A line written as several, each set in as it was.
    fn lines_anew(&self, line: usize, lines: &[String]) -> Change {
        let set_in = set_in_of(self.slip.sheet.line(line));
        let lines: Vec<String> = lines.iter().map(|line| format!("{set_in}{line}")).collect();
        self.slip.sheet.line_anew(line, &lines.join("\n"))
    }

    fn line_not_needed(&self, to: usize) -> Mend {
        if self.is_alone_until(to) {
            own(
                vec![self.slip.sheet.line_out(self.slip.line)],
                "This line is not needed here.",
            )
        } else {
            Mend::Drop
        }
    }

    /// The kind of a thing of this sketch, by the line that made it.
    fn kind_here(&self, thing: &str) -> Option<&'static str> {
        if thing.ends_with(".led") {
            return Some("Light");
        }
        if thing.ends_with(".button") {
            return Some("Button");
        }
        things::kind_of(&self.slip.sheet.made(thing, self.slip.line)?.value)
    }

    fn is_known_to(&self, part: &str) -> bool {
        calls::does(part, &self.word).is_some()
            || calls::known_here_as(part, &self.word).is_some()
            || held_by(part, &self.word).is_some()
    }

    /// In brackets, unless it stands by itself where it goes: `!(count % 2 == 0)`.
    fn guarded(&self, put: String, to: usize, may_be_compared: bool) -> String {
        const BEFORE: [&str; 5] = ["if", "while", "return", "in", "match"];
        let bare = self.slip.bare();
        let before = cut(&bare, 1, self.from);
        let before = before.trim();
        let behind = cut(&bare, to, usize::MAX);
        let behind = behind.trim_start();
        let is_compared = ["==", "!=", "<=", ">="].iter().any(|sign| before.ends_with(sign));
        let begins = before.is_empty()
            || before.ends_with(['(', ',', '{', '[', ';', '|'])
            || before.ends_with("&&")
            || before.ends_with('=') && (may_be_compared || !is_compared)
            || BEFORE
                .iter()
                .any(|word| before == *word || before.ends_with(&format!(" {word}")));
        let ends = behind.is_empty()
            || behind.starts_with([')', ',', ';', '{', '}', ']'])
            || behind.starts_with("&&")
            || behind.starts_with("||")
            || may_be_compared && ["<", ">", "==", "!="].iter().any(|sign| behind.starts_with(sign));
        if begins && ends {
            put
        } else {
            format!("({put})")
        }
    }

    /// The line that prints, inside another that opens a block. Nothing when it does more than print.
    fn printed_inside(&self, opens: &str, line: &str) -> Option<Change> {
        let bare = self.slip.bare();
        let alone = bare.trim();
        let prints = alone.starts_with("println!(") || alone.starts_with("print!(");
        let is_one = alone.ends_with(");") && alone.matches(';').count() == 1;
        (prints && is_one).then(|| self.slip.sheet.in_a_block(self.slip.line, opens, line))
    }

    // ---------------------------------------------------------------- brackets, signs, `Option`

    /// `board.led.on = true;`: a part is told with a word, not with a sign.
    fn set_with_a_sign(&self) -> Option<Found> {
        const YES: [&str; 8] = ["on", "high", "state", "value", "level", "is_on", "is_high", "lit"];
        const NO: [&str; 4] = ["off", "low", "is_off", "is_low"];
        let part = self.part()?;
        let bare = self.slip.bare();
        let behind = cut(&bare, self.end(), usize::MAX);
        let sign = behind.trim_start();
        let is_set = sign.starts_with('=') && !sign.starts_with("==") && sign.trim_end().ends_with(';');
        if !is_set || self.asked.inside.is_some() {
            return None;
        }
        let spaces = behind.chars().take_while(|letter| *letter == ' ').count();
        let last = bare.trim_end().chars().count();
        let value = cut(self.slip.source, self.end() + spaces + 1, last).trim().to_string();
        let word = self.word.as_str();
        let told = match (part, truth_in(&value)) {
            ("Light" | "Pin", Some(truth)) if YES.contains(&word) => Some(truth),
            ("Light" | "Pin", Some(truth)) if NO.contains(&word) => Some(!truth),
            _ => None,
        };
        let put = match told {
            Some(yes) => Some(match (part, yes) {
                ("Light", true) => "on()".to_string(),
                ("Light", false) => "off()".to_string(),
                (_, true) => "high()".to_string(),
                (_, false) => "low()".to_string(),
            }),
            None => {
                // `(255, 0, 0)` brings its own round brackets.
                let whole =
                    bracketed(&value).filter(|(_, taken)| value.starts_with('(') && *taken == value.chars().count());
                let inside = Some(whole.map_or(value.clone(), |(inside, _)| inside));
                calls::in_its_words(
                    part,
                    &Asked {
                        inside,
                        ..self.asked.clone()
                    },
                )
            }
        };
        let change = put.map(|put| self.over(self.slip.column, last, put));
        say_with_line(
            self.slip,
            words::SET_NOT_GIVEN,
            own_if(change, "A dot and a word tell it what to do."),
        )
    }

    /// `board.led.on;` and `board.led().on();`: brackets where something is done, and only there.
    fn brackets(&self) -> Option<Found> {
        const WANT_A_VALUE: [&str; 9] = [
            "contains",
            "starts_with",
            "ends_with",
            "find",
            "pow",
            "min",
            "max",
            "clamp",
            "split",
        ];
        if self.slip.code == "E0615" {
            let of_the_kit = self.part().and_then(|part| calls::does(part, &self.word));
            let wants_more = of_the_kit.map_or(WANT_A_VALUE.contains(&self.word.as_str()), |word| {
                calls::takes(word) > 0
            });
            let mend = if wants_more { Mend::Drop } else { Mend::Keep };
            return say(brackets_missing(&format!("{}.{}", self.of, self.word)), mend);
        }
        // `board.button(5)` asks for a button on a pin, and that is answered further down.
        let asks_for_a_part = self.part() == Some("Board") && !self.inside().is_empty();
        if !self.slip.label.starts_with("field, not a method") || asks_for_a_part {
            return None;
        }
        let means = format!(
            "`{}` is a value that is simply there. Round brackets are for what has to be done first.",
            self.word
        );
        say_with_line(
            self.slip,
            Help {
                means: kept(means),
                ..words::NOT_A_METHOD
            },
            Mend::Keep,
        )
    }

    /// `knob.kilo().unwrap()`: the value is there already.
    fn nothing_to_unwrap(&self) -> Option<Found> {
        const OPENS: [&str; 6] = [
            "unwrap",
            "expect",
            "unwrap_or",
            "unwrap_or_default",
            "unwrap_or_else",
            "ok",
        ];
        let sort = sort_of(self.kind);
        if !OPENS.contains(&self.word.as_str()) || matches!(sort, Sort::Maybe | Sort::Outcome | Sort::Function) {
            return None;
        }
        let help = if sort == Sort::Nothing {
            words::UNWRAPPED_NOTHING
        } else {
            words::NOTHING_TO_UNWRAP
        };
        say_with_line(
            self.slip,
            help,
            own(vec![self.taken_out()], "Nothing has to be taken out here."),
        )
    }

    /// `sonar.distance_cm().max(5)` and `dht.read().temperature`: there may be no value.
    fn may_be_missing(&self) -> Option<Found> {
        let slip = self.slip;
        let sort = sort_of(self.kind);
        if !matches!(sort, Sort::Maybe | Sort::Outcome) {
            return None;
        }
        const ITS_WORDS: [&str; 14] = [
            "as_mut",
            "as_ref",
            "is_some",
            "is_none",
            "is_some_and",
            "is_none_or",
            "is_ok",
            "is_err",
            "unwrap_or",
            "unwrap_or_default",
            "map_or",
            "and_then",
            "or_else",
            "ok_or",
        ];
        let held = inner(self.kind);
        // `screen.asMut()`: a word of the `Option` itself, written like those of other languages.
        let small = names::begun_small(&self.word);
        if small != self.word && ITS_WORDS.contains(&small.as_str()) {
            let help = Help {
                title: titled(format!("`{}` is written `{small}`", self.word), words::SPELLED.title),
                ..words::SPELLED
            };
            let mend = own(vec![slip.at_mark(small)], "The words of a name are joined with `_`.");
            return say_with_line(slip, help, mend);
        }
        if proposes_a_similar_one(slip) && !self.is_known_to(short(held)) {
            return say(words::SPELLED, Mend::Keep);
        }
        let help = still_inside(&self.of, self.kind);
        // Each `heard()` takes a line, so two of them would each take one.
        let stands_once = self.of != "heard()" || slip.sheet.places_of("heard").len() == 1;
        if short(held) == "Line" && self.word == "is" && stands_once {
            let put = format!("{}.is_some_and(|line| line.is({}))", self.of, self.inside());
            return say_with_line(
                slip,
                help,
                own(vec![self.anew(put)], "It is true only when a line has come."),
            );
        }
        if let Some(change) = self.settled_where_it_is_made(held) {
            return say(
                help,
                own(
                    vec![change],
                    "When it does not answer, the program stops there and says so.",
                ),
            );
        }
        let name = name_for(&self.of, held);
        let name = name.strip_prefix("mut ").unwrap_or(&name);
        let mut line = slip.source.trim().replace(&self.of, name);
        let shows_plainly = |kind: &str| matches!(sort_of(kind), Sort::Tenths | Sort::Whole | Sort::Fraction);
        if line.matches("{:?}").count() == 1 && held_by(short(held), &self.word).is_some_and(shows_plainly) {
            line = line.replace("{:?}", "{}");
        }
        if self.of.is_empty() {
            return say(help, Mend::Drop);
        }
        let case = if sort == Sort::Outcome { "Ok" } else { "Some" };
        let opens = format!("if let {case}({name}) = {}", self.of);
        if let Some(change) = self.printed_inside(&opens, &line) {
            return say(help, own(vec![change], "It is printed only when there is a value."));
        }
        // Asked in a block of its own, or only when something else is true, it would be asked at
        // another time.
        let bare = slip.bare();
        let is_asked_first = !cut(&bare, 1, self.from).contains('{') && !bare.contains("&&") && !bare.contains("||");
        let changes = is_asked_first
            .then(|| slip.sheet.set_inside(slip.line, &opens, &line))
            .flatten();
        say(
            help,
            own(changes.unwrap_or_default(), "This runs only when there is a value."),
        )
    }

    /// `let mut screen = Lcd::new(&bus);` holds a screen only when one answers. The line that makes
    /// it is the place to settle that, once for all that follows.
    fn settled_where_it_is_made(&self, held: &str) -> Option<Change> {
        let part = thing_of(self.slip, held)?;
        let made = self.slip.sheet.made(&self.of, self.slip.line)?;
        let line = self.slip.sheet.line(made.line).trim();
        let name = &self.of;
        let value = &made.value;
        if line != format!("let {name} = {value};") && line != format!("let mut {name} = {value};") {
            return None;
        }
        let lines = [
            format!("let Some(mut {name}) = {value} else {{"),
            format!("    panic!(\"No {part} answers. Check its wires.\");"),
            "};".to_string(),
        ];
        Some(self.lines_anew(made.line, &lines))
    }

    /// `board.led.on().off();` and `let relay = board.output(5).high();`: the word before gave
    /// nothing back, so there is nothing to ask.
    fn gives_nothing(&self) -> Option<Found> {
        if sort_of(self.kind) != Sort::Nothing {
            return None;
        }
        let slip = self.slip;
        if let Some((thing, _)) = last_call(&self.of) {
            let second = self.asked_again(thing).filter(|_| self.is_the_whole_line());
            let change =
                second.map(|second| self.lines_anew(slip.line, &[format!("{};", self.of), format!("{second};")]));
            return say(words::ONE_AFTER_THE_OTHER, own_if(change, "One after the other."));
        }
        let made = slip.sheet.made(&self.of, slip.line).filter(|made| made.word == "let");
        let parts = made.as_ref().and_then(|made| {
            let (maker, call) = last_call(&made.value)?;
            things::kind_of(maker)?;
            Some((made.line, maker, call))
        });
        let Some((line, maker, call)) = parts else {
            return say(words::GIVES_NOTHING, Mend::Drop);
        };
        let name = &self.of;
        let first = format!("let mut {name} = {maker};");
        let second = format!("{name}.{call};");
        let whole = slip.sheet.line(line).trim();
        let is_all =
            whole == format!("let {name} = {maker}.{call};") || whole == format!("let mut {name} = {maker}.{call};");
        let help = if is_readable(&first) && is_readable(&second) {
            let step = format!("Make it first, and switch it on the next line: `{first}`, then `{second}`.");
            Help {
                try_this: kept_steps(vec![kept(step)]),
                ..words::KEEPS_NOTHING
            }
        } else {
            words::KEEPS_NOTHING
        };
        let change = is_all.then(|| self.lines_anew(line, &[first, second]));
        say(help, own_if(change, "First made, then told what to do."))
    }

    /// The word asked of the thing that stands further in front: `board.led.off()`. One that stands
    /// alone goes without it: `wait_ms(500)`.
    fn asked_again(&self, thing: &str) -> Option<String> {
        if stands_alone_with(&self.word, self.handed().len()) {
            return Some(format!("{}({})", self.word, self.inside()));
        }
        let call = calls::in_its_words(self.kind_here(thing)?, &self.asked)?;
        Some(format!("{thing}.{call}"))
    }

    /// `wait_ms.delay(500)` and `milsec.elapsed()`: a word without its own brackets.
    fn a_function(&self) -> Option<Found> {
        if sort_of(self.kind) != Sort::Function {
            return None;
        }
        // `let mut board = Board::start;`: the brackets are missing where it is made.
        let sheet = &self.slip.sheet;
        // `scale.tare()` above `let mut scale = Hx711::new(...)`: up to there `scale` is a word of the
        // libraries.
        let below = sheet
            .every_made(&self.of)
            .into_iter()
            .find(|made| made.word == "let" && made.line > self.slip.line);
        if let Some(made) = below.filter(|_| sheet.made(&self.of, self.slip.line).is_none()) {
            return names::made_below(self.slip, &made);
        }
        let made = sheet.made(&self.of, self.slip.line).filter(|made| made.word == "let");
        if let Some(made) = made.filter(|made| made.value.contains("::") && !made.value.ends_with(')')) {
            let bare = sheet.bare(made.line);
            let place = bare.rfind(made.value.as_str()).map(|at| bare[..at].chars().count() + 1);
            let change = place.map(|at| {
                let behind = at + made.value.chars().count();
                sheet.change(made.line, behind, behind, "()")
            });
            let mend = own_if(change, "With its brackets it is called, and gives something back.");
            return say_with_line(self.slip, brackets_missing(&made.value), mend);
        }
        let fits = self.asked.inside.is_some() && stands_alone_with(&self.of, self.handed().len());
        let change = fits.then(|| self.anew(format!("{}({})", self.of, self.inside())));
        say_with_line(
            self.slip,
            brackets_missing(&self.of),
            own_if(change, "What it takes stands between its own brackets."),
        )
    }

    // ------------------------------------------------------------------------------- the board

    fn the_board(&self) -> Option<Found> {
        if self.part() != Some("Board") {
            return None;
        }
        if self.is_asked_of_the_type() {
            return self.the_plan_of_the_board();
        }
        let rules: [&dyn Fn() -> Option<Found>; 10] = [
            &|| self.a_word_of_another("Board"),
            &|| self.what_stands_alone(),
            &|| self.printed(),
            &|| self.light_or_button(),
            &|| self.a_pin_by_its_name(),
            &|| self.a_measurement(),
            &|| self.a_share_for_a_pin(),
            &|| self.not_here(),
            &|| self.a_part_of_the_libraries(),
            &|| self.a_word_of_the_board(),
        ];
        rules
            .iter()
            .find_map(|rule| rule())
            .or_else(|| self.nearly_or_its_words("Board"))
    }

    /// `Board::new()` and `Board::led.on()`.
    fn the_plan_of_the_board(&self) -> Option<Found> {
        const BEGINS: [&str; 9] = [
            "new", "init", "take", "begin", "default", "setup", "create", "open", "get",
        ];
        let slip = self.slip;
        let board = slip.board();
        if BEGINS.contains(&self.word.as_str()) {
            return match board {
                Some(_) => say(words::STARTED_ALREADY, Mend::Drop),
                None => say_with_line(
                    slip,
                    words::BOARD_START,
                    own(vec![self.word_anew("start()")], "The one word that starts it."),
                ),
            };
        }
        let is_a_word = kit_guide::named(&self.word).iter().any(|word| word.owner == "Board");
        let Some(board) = board.filter(|_| is_a_word) else {
            return self.nearly_or_its_words("Board");
        };
        let change = self.over(self.from, slip.column, format!("{board}."));
        say_with_line(
            slip,
            plan_and_thing("Board", &board),
            own(vec![change], "The board, as it is called in this sketch."),
        )
    }

    /// `board.delay(500)`: waiting and the clock belong to no part of the board.
    fn what_stands_alone(&self) -> Option<Found> {
        self.asked.inside.as_ref()?;
        let inside = self.inside();
        let handed = self.handed().len();
        let put = match self.word.as_str() {
            "delay" | "sleep" | "wait" | "pause" => big_library::waited(inside),
            "delay_ms" | "sleep_ms" | "delayMillis" if handed == 1 => Some(format!("wait_ms({inside})")),
            "delay_us" | "sleep_us" | "delayMicroseconds" if handed == 1 => Some(format!("wait_us({inside})")),
            "millis" | "uptime" | "now" if handed == 0 => Some("milsec()".to_string()),
            "micros" if handed == 0 => Some("microsec()".to_string()),
            word if stands_alone_with(word, handed) => Some(format!("{word}({inside})")),
            _ => None,
        }?;
        let mend = own(vec![self.anew(put)], "It stands by itself, without the board.");
        say_with_line(self.slip, words::STANDS_ALONE, mend)
    }

    /// `board.print("hi")` and `board.serial.println("hi")`.
    fn printed(&self) -> Option<Found> {
        const PORTS: [&str; 5] = ["serial", "Serial", "console", "uart", "usb"];
        let (asked, to, help) = if PORTS.contains(&self.word.as_str()) {
            let next = Asked::of(&self.behind())?;
            let to = self.end() + next.long;
            (next, to, elsewhere::SERIAL_PRINT)
        } else {
            (self.asked.clone(), self.end(), words::STANDS_ALONE)
        };
        if asked.word == "begin" {
            return say(elsewhere::SERIAL_BEGIN, self.line_not_needed(to));
        }
        if !matches!(asked.word.as_str(), "print" | "println" | "log" | "write_line") {
            return None;
        }
        let value = asked.inside.as_deref()?.trim();
        let put = match unquoted(value) {
            Some(text) if !text.contains(['{', '}']) => Some(format!("println!({value})")),
            Some(_) => None,
            None if value.is_empty() => Some("println!()".to_string()),
            None => {
                (arguments(value).len() == 1 && !value.contains('"')).then(|| format!("println!(\"{{}}\", {value})"))
            }
        };
        let change = put.map(|put| self.over(self.from, to, put));
        say_with_line(
            self.slip,
            help,
            own_if(change, "It writes a line to the serial monitor."),
        )
    }

    /// `board.light.on()`, `board.LED.on()` and `board.led_on()`.
    fn light_or_button(&self) -> Option<Found> {
        let word = self.word.to_lowercase();
        let is_empty = self.inside().is_empty();
        let here = if is_empty && LIGHTS.contains(&word.as_str()) {
            "led"
        } else if is_empty && BUTTONS.contains(&word.as_str()) {
            "button"
        } else {
            things::light_or_button(&self.word, &self.asked)?
        };
        let help = if here.starts_with("led") {
            words::LIGHT_ON_THE_BOARD
        } else {
            words::BUTTON_ON_THE_BOARD
        };
        let mend = own(
            vec![self.word_anew(here)],
            "The light and the button are parts of the board.",
        );
        say_with_line(self.slip, help, mend)
    }

    /// `board.gpio5.high()` and `board.digital_write(5, true)`: the pin is asked for once, above
    /// the loop, and then told what to do.
    fn a_pin_by_its_name(&self) -> Option<Found> {
        let word = self.word.as_str();
        if word == "pins" {
            return say(words::PIN_BY_NUMBER, Mend::Drop);
        }
        let named = things::pin_in(word).filter(|_| self.asked.inside.is_none());
        if let Some(pin) = named {
            let next = Asked::of(&self.behind()).filter(|next| next.inside.is_some());
            let changes = next.and_then(|next| self.through_a_pin(&pin.to_string(), &next, self.end() + next.long));
            return say(words::PIN_BY_NUMBER, own(changes.unwrap_or_default(), NAMED_ABOVE));
        }
        let handed = self.handed();
        let asked = |word: &str, inside: &str| Asked {
            word: word.to_string(),
            inside: Some(inside.to_string()),
            long: 0,
        };
        let (help, pin, asked) = match (word, handed.as_slice()) {
            ("digital_write" | "digitalWrite", [pin, level]) => (elsewhere::DIGITAL_WRITE, pin, asked("set", level)),
            ("digital_read" | "digitalRead", [pin]) => (elsewhere::DIGITAL_READ, pin, asked("is_high", "")),
            _ => return None,
        };
        let changes = self.through_a_pin(pin, &asked, self.end());
        say(help, own(changes.unwrap_or_default(), NAMED_ABOVE))
    }

    /// `let mut pin_5 = board.output(5);` above the loop, and `pin_5.high()` here. Not for a pin
    /// the sketch or the board has in use: it is given out once.
    fn through_a_pin(&self, pin: &str, asked: &Asked, to: usize) -> Option<Vec<Change>> {
        let slip = self.slip;
        let number: u8 = pin.parse().ok()?;
        slip.board()?;
        let call = match (asked.word.as_str(), asked.inside.as_deref().and_then(truth_in)) {
            ("set", Some(true)) => "high()".to_string(),
            ("set", Some(false)) => "low()".to_string(),
            _ => calls::in_its_words("Pin", asked)?,
        };
        let name = format!("pin_{number}");
        if things::is_given_out(slip, &number.to_string()) || !slip.sheet.every_made(&name).is_empty() {
            return None;
        }
        let made = if call.starts_with("is_") {
            format!("let {name} = board.input_pullup({number});")
        } else {
            format!("let mut {name} = board.output({number});")
        };
        let above = slip.sheet.above_the_loop(slip.line, &[made])?;
        Some(vec![above, self.over(self.from, to, format!("{name}.{call}"))])
    }

    /// `board.analog_read(ANALOG)`: the pin is made into a thing once, and then asked.
    fn a_measurement(&self) -> Option<Found> {
        if !matches!(
            self.word.as_str(),
            "analog_read" | "analogRead" | "read_analog" | "adc_read"
        ) {
            return None;
        }
        let slip = self.slip;
        let pin = self.inside();
        let is_free = slip.sheet.every_made("knob").is_empty() && !slip.sheet.has(&format!(".analog({pin}"));
        let above = Some(format!("let mut knob = board.analog({pin});"))
            .filter(|_| is_free && matches!(pin, "ANALOG" | "ANALOG_B"))
            .and_then(|made| slip.sheet.above_the_loop(slip.line, &[made]));
        let changes = above.map_or_else(Vec::new, |above| vec![above, self.anew("knob.kilo()")]);
        say(
            elsewhere::ANALOG_READ,
            own(changes, "From 0 to 1000, where Arduino gives 0 to 1023."),
        )
    }

    /// `board.analog_write(5, 128)`: the pin is made into a thing once, above the loop, and is told
    /// here how much of the time it is on.
    fn a_share_for_a_pin(&self) -> Option<Found> {
        let word = self.word.as_str();
        if !matches!(word, "analog_write" | "analogWrite" | "ledc_write" | "ledcWrite" | "pwm_write") {
            return None;
        }
        let handed = self.handed();
        let [pin, share] = handed.as_slice() else {
            return None;
        };
        let slip = self.slip;
        let number: u8 = pin.parse().ok()?;
        let share = whole_of(share).filter(|share| (0..=255).contains(share))?;
        let percent = (share * 100 + 127) / 255;
        let name = format!("pin_{number}");
        if things::is_given_out(slip, pin) || !slip.sheet.every_made(&name).is_empty() {
            return None;
        }
        let made = format!("let mut {name} = {}.pwm({number});", slip.board()?);
        let above = slip.sheet.above_the_loop(slip.line, &[made])?;
        let here = self.over(self.from, self.end(), format!("{name}.percent({percent})"));
        say(elsewhere::ANALOG_WRITE, own(vec![above, here], NAMED_ABOVE))
    }

    /// What the libraries have no word for on the board.
    fn not_here(&self) -> Option<Found> {
        // "board.reset()", "board.deep_sleep(10)": both words stand alone, with nothing in front of them.
        let alone = match self.word.as_str() {
            "reset" | "restart" | "reboot" => Some(self.anew("restart()")),
            "deep_sleep" => Some(self.over(self.from, self.slip.column, "")),
            _ => None,
        };
        if let Some(change) = alone {
            return say(elsewhere::ESP_SYSTEM, own(vec![change], "The word stands alone, with nothing in front of it."));
        }
        let help = match self.word.as_str() {
            "pin_mode" | "pinMode" => elsewhere::PIN_MODE,
            "analog_write" | "analogWrite" | "ledc" | "ledc_write" => elsewhere::ANALOG_WRITE,
            "spi" | "spi_bus" => elsewhere::SPI_BUS,
            "wifi" | "wlan" | "connect_wifi" | "wifi_connect" => elsewhere::WIFI,
            "tone" | "beep" | "play_tone" => elsewhere::TONE,
            "attach_interrupt" | "attachInterrupt" => elsewhere::INTERRUPT,
            _ => return None,
        };
        say(help, Mend::Drop)
    }

    /// `board.servo(5)`: a part is made with its own word, from a pin of the board.
    fn a_part_of_the_libraries(&self) -> Option<Found> {
        self.asked.inside.as_ref()?;
        let word = if self.word == "led" {
            "light".to_string()
        } else {
            self.word.to_lowercase()
        };
        let library = KIT_LIBRARIES
            .iter()
            .find(|library| !matches!(library.word, "Board" | "Line") && handle(library.word) == word)?;
        let made = making(self.slip, library.word, &self.handed());
        let help = how_it_is_made(self.slip, library.word);
        if self.behind().trim_start().starts_with('.') {
            let changes = made.and_then(|made| self.with_a_name(&word, &made));
            return say(help, own(changes.unwrap_or_default(), NAMED_ABOVE));
        }
        say_with_line(
            self.slip,
            help,
            own_if(made.map(|made| self.anew(made)), "Made from a pin of the board."),
        )
    }

    /// `board.button(5).is_pressed()` would ask for the pin on every round of the loop. So the
    /// part gets a name above it, `button_5`, and here the name is asked.
    fn with_a_name(&self, word: &str, made: &str) -> Option<Vec<Change>> {
        let sheet = &self.slip.sheet;
        let handed = self.handed();
        let name = match handed.as_slice() {
            [pin] if pin.parse::<u8>().is_ok() => format!("{word}_{pin}"),
            _ => word.to_string(),
        };
        if !sheet.every_made(&name).is_empty() || handed.iter().any(|pin| things::is_given_out(self.slip, pin)) {
            return None;
        }
        let above = sheet.above_the_loop(self.slip.line, &[format!("let mut {name} = {made};")])?;
        Some(vec![above, self.over(self.from, self.end(), name)])
    }

    /// `board.digital_output(5)`. A pin is given out once, so the line is written anew only where
    /// it gets a name.
    fn a_word_of_the_board(&self) -> Option<Found> {
        let here = calls::known_here_as("Board", &self.word)?;
        let gets_a_name = self.slip.source.trim_start().starts_with("let ");
        let call = calls::in_its_words("Board", &self.asked).filter(|_| gets_a_name);
        say_with_line(
            self.slip,
            called(words::CALLED_OTHERWISE, &self.word, here),
            own_if(call.map(|call| self.word_anew(call)), SAME_HERE),
        )
    }

    // -------------------------------------------------------------------- the parts and readings

    fn a_part(&self) -> Option<Found> {
        let part = self.part()?;
        if self.is_asked_of_the_type() {
            return self.made_from_its_type(part);
        }
        if let Some(found) = self.a_special_word(part) {
            return Some(found);
        }
        if let Some(found) = things::ready_once_made(self.slip, &self.asked) {
            return Some(found);
        }
        // `blink.isDue()`: its own word, written like those of other languages.
        let small = names::begun_small(&self.word);
        if small != self.word && calls::does(part, &small).is_some() {
            let help = Help {
                title: titled(format!("`{}` is written `{small}`", self.word), words::SPELLED.title),
                lesson: Some(lesson_of(part)),
                ..words::SPELLED
            };
            let mend = own(
                vec![self.slip.at_mark(small)],
                "The words of a name are joined with `_`.",
            );
            return say_with_line(self.slip, help, mend);
        }
        // `getDistance` is known as `get_distance`.
        let in_small = Asked {
            word: small,
            inside: self.asked.inside.clone(),
            ..self.asked
        };
        let call = calls::in_its_words(part, &self.asked).or_else(|| calls::in_its_words(part, &in_small));
        let here = call
            .as_deref()
            .and_then(|call| call.split('(').next())
            .or(calls::known_here_as(part, &self.word));
        let Some(here) = here else {
            return self.a_word_of_another(part).or_else(|| self.nearly_or_its_words(part));
        };
        let help = Help {
            lesson: Some(lesson_of(part)),
            ..called(words::CALLED_OTHERWISE, &self.word, here)
        };
        let change = call.as_ref().map(|call| self.word_anew(call.as_str()));
        say_with_line(self.slip, help, own_if(change, SAME_HERE))
    }

    /// `board.tone(440, 200)` where the sketch has a `buzzer`, and `servo.turn_to(90, 500)` where the
    /// line that makes `servo` makes something else.
    fn a_word_of_another(&self, part: &'static str) -> Option<Found> {
        let (slip, word) = (self.slip, self.word.as_str());
        let owners = things::owners_of(word);
        let is_a_light = owners.iter().any(|owner| matches!(*owner, "Light" | "Button"));
        // The light on the board may be meant as well.
        if owners.is_empty() || self.asked.inside.is_none() || part == "Board" && is_a_light {
            return None;
        }
        let general = words::WORD_OF_ANOTHER;
        if let [(thing, kind)] = things::things(slip, &owners).as_slice() {
            let help = Help {
                title: titled(
                    format!("`{word}` is asked of `{thing}`, not of `{}`", self.of),
                    general.title,
                ),
                lesson: Some(lesson_of(kind)),
                ..general
            };
            let change = self.over(self.from, slip.column, format!("{thing}."));
            let mend = own(vec![change], format!("It is `{thing}` that has this word."));
            return say_with_line(slip, help, mend);
        }
        let [owner] = owners.as_slice() else {
            return None;
        };
        let sheet = &slip.sheet;
        let made = sheet.made(&self.of, slip.line).filter(|made| made.word == "let")?;
        let maker = made.value.strip_prefix(part)?.strip_prefix("::")?;
        let maker = &maker[..maker.find('(')?];
        let old = makers_of(part).into_iter().find(|known| known.name == maker)?;
        let new = *makers_of(owner).first()?;
        let bare = sheet.bare(made.line);
        let at = bare
            .find(made.value.as_str())
            .map(|at| bare[..at].chars().count() + 1)?;
        let long = part.len() + "::".len() + maker.chars().count();
        // A `lamp` that is asked whether it is pressed stays a lamp.
        let may_be_one = things::may_be_for(&self.of, owner);
        let is_alike = pins::pins_of(old) == pins::pins_of(new) && !pins::pins_of(new).contains(&0) && may_be_one;
        let change = is_alike.then(|| sheet.change(made.line, at, at + long, format!("{owner}::{}", new.name)));
        let help = Help {
            title: titled(
                format!(
                    "`{word}` is a word of `{owner}`, and `{}` was made as a `{part}`",
                    self.of
                ),
                general.title,
            ),
            lesson: Some(lesson_of(owner)),
            ..general
        };
        say_with_line(slip, help, own_if(change, "Made as the part that has this word."))
    }

    /// `Servo::attach(9)` and `Every::seconds(5)`: made with a word it does not have.
    fn made_from_its_type(&self, part: &'static str) -> Option<Found> {
        let handed = self.handed();
        let each = match self.word.as_str() {
            "seconds" | "secs" | "sec" | "from_secs" => Some(1_000),
            "minutes" | "mins" | "from_mins" => Some(60_000),
            _ => None,
        };
        let made = match (part, each, handed.as_slice()) {
            ("Every", Some(each), [count]) => whole_of(count)
                .filter(|count| (1..=1_000).contains(count))
                .map(|count| format!("Every::ms({})", count * each)),
            ("Every", Some(_), _) => None,
            // `true` says elsewhere that the button pulls its pin low. Here every one does.
            ("Button", _, [pin, truth]) if truth == "true" => making(self.slip, part, std::slice::from_ref(pin)),
            _ => making(self.slip, part, &handed),
        };
        say_with_line(
            self.slip,
            how_it_is_made(self.slip, part),
            own_if(made.map(|made| self.anew(made)), "The same, made with its own word."),
        )
    }

    /// `led.set_brightness(128)`, `lamp.set_duty(128)` and `motor.backward(255)`: half of what
    /// Arduino counts to is 50 here. Up to 100 the number may be a percent already, and stays what
    /// it is. `sign` is a minus where the other way is meant.
    fn share_of(&self, part: &str, here: &'static str, sign: &str) -> Option<Found> {
        let handed = self.handed();
        let (share, says) = match handed.as_slice() {
            [] => ("50".to_string(), "From 0 to 100.".to_string()),
            [share] => match (whole_of(share), truth_in(share)) {
                (Some(255), _) => ("100".to_string(), "From 0 to 100, where Arduino counts to 255.".to_string()),
                (Some(number), _) if (101..255).contains(&number) => {
                    let percent = (number * 100 + 127) / 255;
                    (percent.to_string(), format!("From 0 to 100: {number} of 255 is {percent} of 100."))
                }
                (None, Some(is_on)) => (if is_on { "100" } else { "0" }.to_string(), "From 0 to 100.".to_string()),
                // What is worked out gets a bracket around it before a minus.
                (None, _) if !sign.is_empty() && !is_a_name(share) => return None,
                _ => (share.clone(), "From 0 to 100, where Arduino counts to 255.".to_string()),
            },
            _ => return None,
        };
        let says = if sign.is_empty() { says } else { "Below zero it turns the other way.".to_string() };
        let change = self.word_anew(format!("{here}({sign}{share})"));
        let help = Help {
            lesson: Some(lesson_of(part)),
            ..called(words::CALLED_OTHERWISE, &self.word, here)
        };
        say_with_line(self.slip, help, own(vec![change], says))
    }

    /// `lamp.percent(knob.read())`: whether this stands alone in the brackets of a word that takes a
    /// share of a hundred.
    fn goes_into_a_share(&self) -> bool {
        let before = cut(&self.slip.bare(), 1, self.from);
        let takes_a_share = [".percent(", ".brightness(", ".speed("];
        takes_a_share.iter().any(|word| before.ends_with(word)) && self.behind().starts_with(')')
    }

    /// `let mut lamp = board.output(5);` and further down `lamp.percent(50)`: the line that makes it
    /// says `pwm`, when all that is asked of it a pin that beats can do.
    fn a_pin_that_is_dimmed(&self) -> Option<Found> {
        let (slip, sheet) = (self.slip, &self.slip.sheet);
        let is_made_once = sheet.every_made(&self.of).len() == 1;
        let made = sheet.made(&self.of, slip.line).filter(|made| made.word == "let" && is_made_once);
        let changes = made.and_then(|made| {
            let asks = format!("{}.output(", slip.board()?);
            let bare = sheet.bare(made.line);
            let at = bare.find(&asks)?;
            let to = bare[..at].chars().count() + asks.chars().count();
            let mut changes = self.asked_like("Pwm", made.line, None)?;
            changes.push(sheet.change(made.line, to - "output".len(), to, "pwm"));
            Some(changes)
        });
        let says = "The line above the loop makes a pin that beats.";
        say(elsewhere::ANALOG_WRITE, own(changes.unwrap_or_default(), says))
    }

    /// Words that are more than another name for something the part can do.
    fn a_special_word(&self, part: &'static str) -> Option<Found> {
        const DIMS: [&str; 10] = [
            "brightness",
            "set_brightness",
            "setBrightness",
            "fade",
            "dim",
            "duty",
            "set_duty",
            "pwm",
            "analog_write",
            "analogWrite",
        ];
        let slip = self.slip;
        let word = self.word.as_str();
        let is_empty = self.inside().is_empty();
        match part {
            "Light" if matches!(word, "blink" | "flash") => {
                let wait = if self.handed().len() == 1 { self.inside() } else { "500" };
                let lines = [format!("{}.toggle();", self.of), format!("wait_ms({wait});")];
                let change = self.is_the_whole_line().then(|| self.lines_anew(slip.line, &lines));
                say(
                    words::BLINK_IS_TWO,
                    own_if(change, "In the loop, the two make it blink."),
                )
            }
            "Light" if is_empty && color_of(word).is_some() => {
                let put = format!("color({})", color_of(word)?);
                let mend = own(vec![self.word_anew(put)], "Red, green and blue, each from 0 to 255.");
                say_with_line(slip, called(words::CALLED_OTHERWISE, word, "color"), mend)
            }
            "Light" if word != "brightness" && DIMS.contains(&word) => self.share_of(part, "brightness", ""),
            "Pwm" if DIMS.contains(&word) || matches!(word, "set" | "write" | "set_percent" | "set_power" | "speed") => {
                self.share_of(part, "percent", "")
            }
            "Motor" if matches!(word, "backward" | "backwards" | "back" | "reverse") => {
                self.share_of(part, "speed", "-")
            }
            "Motor" if matches!(word, "forward" | "ahead" | "run" | "drive" | "set_speed" | "setSpeed" | "power") => {
                self.share_of(part, "speed", "")
            }
            "Motor" if matches!(word, "turn" | "turn_to" | "rotate" | "angle" | "step" | "steps" | "degrees") => {
                say(words::MOTOR_HAS_NO_ANGLE, Mend::Drop)
            }
            "Pin" if DIMS.contains(&word) || matches!(word, "percent" | "kilo" | "hertz") => self.a_pin_that_is_dimmed(),
            "Analog" if is_empty && calls::known_here_as("Analog", word) == Some("kilo") && self.goes_into_a_share() => {
                let change = self.anew(format!("{}.kilo() / 10", self.of));
                let says = "A knob gives 0 to 1000, and a tenth of that goes to 100.";
                let help = Help {
                    lesson: Some(lesson_of(part)),
                    ..called(words::CALLED_OTHERWISE, word, "kilo")
                };
                say_with_line(slip, help, own(vec![change], says))
            }
            "Pin" if matches!(word, "is_pressed" | "pressed" | "isPressed" | "was_pressed") => self.a_pin_pressed(),
            "Analog" if matches!(word, "percent" | "percentage") => {
                // A dot behind it would be asked of the 10 alone.
                let is_asked_on = self.behind().trim_start().starts_with('.');
                let put = self.guarded(format!("{}.kilo() / 10", self.of), self.end(), true);
                let change = (!is_asked_on).then(|| self.anew(put));
                let help = called(words::CALLED_OTHERWISE, word, "kilo");
                say_with_line(slip, help, own_if(change, "From 0 to 100."))
            }
            "Analog" if matches!(word, "is_high" | "is_low" | "digital_read") => {
                say(words::KNOB_IS_A_NUMBER, Mend::Drop)
            }
            "Servo" if is_empty && matches!(word, "read" | "angle" | "position" | "get" | "get_angle" | "degrees") => {
                say(words::SERVO_IS_TOLD, Mend::Drop)
            }
            "Every" if matches!(word, "reset" | "restart") => {
                let made = slip
                    .sheet
                    .made(&self.of, slip.line)
                    .filter(|made| made.value.starts_with("Every::ms("));
                let change = made
                    .filter(|_| self.is_the_whole_line())
                    .map(|made| self.anew(format!("{} = {}", self.of, made.value)));
                say_with_line(slip, words::SET_BACK, own_if(change, "A new one begins to count now."))
            }
            "Buzzer" if matches!(word, "noTone" | "no_tone" | "stop" | "off" | "mute" | "silence") => {
                say(words::ENDS_BY_ITSELF, self.line_not_needed(self.end()))
            }
            "Lcd" | "Oled" if is_empty && matches!(word, "display" | "flush" | "update" | "refresh" | "show") => {
                say(words::SHOWN_AT_ONCE, self.line_not_needed(self.end()))
            }
            "Dht" => self.one_of_two_values(),
            _ => None,
        }
    }

    /// `door.is_pressed()` asked of a pin. Pressed is a word of a `Button`, and one is made from
    /// a pin, except for the button on the board, which is there already.
    fn a_pin_pressed(&self) -> Option<Found> {
        let slip = self.slip;
        let sheet = &slip.sheet;
        let help = if is_readable(&self.of) {
            let step = kept(format!("Write `{}.is_low()`.", self.of));
            Help {
                try_this: kept_steps(vec![step]),
                ..words::PIN_PRESSED
            }
        } else {
            words::PIN_PRESSED
        };
        let made = sheet.made(&self.of, slip.line).filter(|made| made.word == "let");
        let asked = made.as_ref().and_then(|made| {
            let (board, call) = last_call(&made.value)?;
            let (word, pin) = call.strip_suffix(')')?.split_once('(')?;
            (slip.board().as_deref() == Some(board)).then(|| (made.line, board, word, pin.trim()))
        });
        let Some((line, board, word, pin)) = asked else {
            return say(help, Mend::Drop);
        };
        match word {
            "input" | "input_pullup" | "pin" if pin == "BUTTON" => {
                let mut changes = self
                    .asked_like_a_button(line, Some(&format!("{board}.button")))
                    .unwrap_or_default();
                if !changes.is_empty() {
                    changes.push(sheet.line_out(line));
                }
                say(
                    words::BUTTON_IS_THERE,
                    own(changes, "The button is a part of the board."),
                )
            }
            "input_pullup" if self.word != "was_pressed" => say_with_line(
                slip,
                help,
                own(vec![self.word_anew("is_low()")], "Low means pressed here."),
            ),
            "input" | "input_pullup" | "pin" => {
                let is_taken = ["led", "button"]
                    .iter()
                    .any(|part| things::is_on_a_board(part, slip, pin));
                let changes = self
                    .asked_like_a_button(line, None)
                    .filter(|_| !is_taken)
                    .map(|mut changes| {
                        let bare = sheet.bare(line);
                        let from = set_in_of(bare).chars().count() + 1;
                        let to = bare.trim_end().chars().count() + 1;
                        let put = format!("let mut {} = Button::at({board}.pin({pin}));", self.of);
                        changes.push(sheet.change(line, from, to, put));
                        changes
                    });
                let says = "A `Button` is made from the pin.";
                say_with_line(slip, words::PIN_AS_BUTTON, own(changes.unwrap_or_default(), says))
            }
            _ => say(help, Mend::Drop),
        }
    }

    fn asked_like_a_button(&self, made: usize, new_name: Option<&str>) -> Option<Vec<Change>> {
        self.asked_like("Button", made, new_name)
    }

    /// Whatever is asked of this name below the line that makes it, in the words of another part,
    /// and the name itself when it gets another. Nothing when that part cannot do one of them.
    fn asked_like(&self, part: &str, made: usize, new_name: Option<&str>) -> Option<Vec<Change>> {
        let sheet = &self.slip.sheet;
        let long = self.of.chars().count();
        let mut changes = Vec::new();
        for (line, column) in sheet.places_of(&self.of) {
            if line == made || cut(sheet.bare(line), 1, column).ends_with('.') {
                continue;
            }
            let dot = column + long;
            let asked = Asked::of(&cut(sheet.line(line), dot, usize::MAX)).filter(|_| sheet.reaches(made, line))?;
            // `lamp.set(true)` is no share of a hundred.
            let is_a_level = asked.inside.as_deref().is_some_and(|inside| truth_in(inside).is_some());
            let put = calls::in_its_words(part, &asked).filter(|_| part != "Pwm" || !is_a_level)?;
            let end = dot + asked.long;
            if cut(sheet.line(line), dot + 1, end) != put {
                changes.push(sheet.change(line, dot + 1, end, put));
            }
            if let Some(name) = new_name {
                changes.push(sheet.change(line, column, dot, name));
            }
        }
        Some(changes)
    }

    /// `dht.readTemperature()`: the sensor gives both of its values at once, or none.
    fn one_of_two_values(&self) -> Option<Found> {
        let small = self.word.to_lowercase();
        let value = if small.contains("temp") {
            "temperature"
        } else if small.contains("hum") {
            "humidity"
        } else {
            return None;
        };
        let opens = format!("if let Some(climate) = {}.read()", self.of);
        let line = format!(
            "{}climate.{value}{}",
            cut(self.slip.source, 1, self.from),
            self.behind()
        );
        let line = if line.matches("{:?}").count() == 1 {
            line.replace("{:?}", "{}")
        } else {
            line
        };
        let step = format!("Write `{opens} {{ ... }}`, and between the braces `climate.{value}`.");
        let help = if is_readable(&self.of) {
            Help {
                try_this: kept_steps(vec![kept(step)]),
                ..words::READ_GIVES_BOTH
            }
        } else {
            words::READ_GIVES_BOTH
        };
        let change = self.printed_inside(&opens, line.trim());
        say(help, own_if(change, "It is printed only when the sensor answers."))
    }

    /// `climate.temp` and `climate.pressure`: what a reading holds goes by fixed names.
    fn a_reading(&self) -> Option<Found> {
        let name = short(self.kind);
        let part = kit_guide::part(name).filter(|_| !self.slip.sheet.known.makes(name))?;
        let holds: Vec<String> = part
            .words
            .iter()
            .filter(|word| word.kind == Kind::Holds)
            .map(|word| word.name.clone())
            .collect();
        if holds.is_empty() {
            return None;
        }
        let asked = self.word.to_lowercase();
        // `altitude` is one slip of the keys away from `latitude`, and means the height.
        const OF_A_PLACE: [(&str, &str); 6] = [
            ("lng", "longitude"),
            ("altitude", "height"),
            ("alt", "height"),
            ("elevation", "height"),
            ("sats", "satellites"),
            ("utc", "time"),
        ];
        let of_a_place = OF_A_PLACE.iter().find(|(there, _)| name == "Place" && *there == asked);
        if let Some((_, held)) = of_a_place {
            let mend = own(vec![self.word_anew(*held)], SAME_HERE);
            return say_with_line(self.slip, called(words::CALLED_OTHERWISE, &self.word, held), mend);
        }
        let is_meant = |held: &&String| {
            asked.len() >= 3 && held.starts_with(&asked)
                || asked.contains(held.as_str())
                || asked.len() > 4 && suggest::slips(&asked, held) <= 2
        };
        if let Some(held) = holds.iter().find(is_meant) {
            let mend = own(vec![self.word_anew(held.as_str())], SAME_HERE);
            return say_with_line(self.slip, called(words::CALLED_OTHERWISE, &self.word, held), mend);
        }
        let other = kit_guide::parts()
            .iter()
            .find(|other| other.name != name && other.name != "Board" && held_by(&other.name, &self.word).is_some());
        let step = match other {
            Some(other) => format!(
                "A `{}` holds it. The Libraries list shows which sensor gives one.",
                other.name
            ),
            None => "The Libraries list shows which sensor measures what.".to_string(),
        };
        let help = Help {
            title: titled(format!("`{name}` holds no `{}`", self.word), words::NO_SUCH_FIELD.title),
            means: kept(format!("What it holds is {}, and nothing else.", in_a_row(&holds))),
            try_this: kept_steps(vec![kept(step)]),
            lesson: Some("the-sensors"),
        };
        say(help, Mend::Drop)
    }

    // ------------------------------------------------------------- the chip's own crate, own types

    fn the_chip(&self) -> Option<Found> {
        let slip = self.slip;
        let name = short(self.kind);
        let word = self.word.as_str();
        if name == "Peripherals" && things::pin_in(word).is_some() {
            return say(words::NO_SUCH_PIN, Mend::Drop);
        }
        if name.starts_with("Atomic") {
            if word == "swap" || word.starts_with("fetch_") || word.starts_with("compare_") {
                return say(words::ONE_GO, Mend::Drop);
            }
            let handed = self.handed();
            let (put, here) = match (word, handed.as_slice()) {
                ("get" | "read" | "value", []) => ("load(Ordering::Relaxed)".to_string(), "load"),
                ("set" | "write", [value]) => (format!("store({value}, Ordering::Relaxed)"), "store"),
                _ => return None,
            };
            let change = slip.sheet.has("Ordering").then(|| self.word_anew(put));
            return say_with_line(
                slip,
                called(words::ATOMIC_CHANGED, word, here),
                own_if(change, SAME_HERE),
            );
        }
        let is_a_pin = matches!(name, "Output" | "Input" | "Flex" | "OutputOpenDrain");
        if !is_a_pin || slip.sheet.known.makes(name) {
            return None;
        }
        if let Some(found) = self.a_level(name) {
            return Some(found);
        }
        let (put, here) = known_as(OF_AN_OUTPUT, word, self.inside())?;
        let general = called(words::CALLED_OTHERWISE, word, here);
        let switches_a_light = matches!(word, "on" | "turn_on" | "off" | "turn_off");
        let steps = if switches_a_light {
            vec![general.try_this[0], LIT_BY_A_LOW_PIN]
        } else {
            general.try_this.to_vec()
        };
        let help = Help {
            lesson: Some("your-first-light"),
            try_this: kept_steps(steps),
            ..general
        };
        say_with_line(slip, help, own(vec![self.word_anew(put)], SAME_HERE))
    }

    /// `led.write(true)`: a pin of the chip's own crate is told high or low by a word of its own.
    fn a_level(&self, name: &str) -> Option<Found> {
        const SETS: [&str; 6] = ["write", "set", "set_state", "set_value", "set_output", "digital_write"];
        let handed = self.handed();
        let [value] = handed.as_slice() else {
            return None;
        };
        if name == "Input" || !SETS.contains(&self.word.as_str()) {
            return None;
        }
        let (put, here) = match truth_in(value) {
            Some(true) => ("set_high()".to_string(), "set_high"),
            Some(false) => ("set_low()".to_string(), "set_low"),
            None if value.starts_with("Level::") => (format!("set_level({value})"), "set_level"),
            None => {
                let value = if is_one_piece(value) {
                    value.clone()
                } else {
                    format!("({value})")
                };
                (format!("set_level({value}.into())"), "set_level")
            }
        };
        let help = Help {
            lesson: Some("your-first-light"),
            ..called(words::CALLED_OTHERWISE, &self.word, here)
        };
        say_with_line(self.slip, help, own(vec![self.word_anew(put)], SAME_HERE))
    }

    fn an_own_type(&self) -> Option<Found> {
        let name = short(self.kind);
        let is_one = |word: &str| self.slip.sheet.types(word).iter().any(|own| own == name);
        if is_one("enum") {
            self.an_own_enum(name)
        } else if is_one("struct") {
            self.an_own_struct(name)
        } else {
            None
        }
    }

    fn an_own_enum(&self, name: &str) -> Option<Found> {
        let begins_small = self.word.starts_with(char::is_lowercase);
        if !self.is_asked_of_the_type() || begins_small && self.asked.inside.is_some() {
            return self.a_skill_of_an_own_type(name);
        }
        let cases = self.slip.sheet.inside_of("enum", name).unwrap_or_default();
        let small = self.word.to_lowercase();
        let meant = cases.iter().find(|case| case.to_lowercase() == small).or_else(|| {
            cases
                .iter()
                .find(|case| small.len() >= 3 && suggest::slips(case, &self.word) <= 1)
        });
        let help = if (1..=4).contains(&cases.len()) {
            let means = format!("`{name}` has {}, and no other case.", in_a_row(&cases));
            Help {
                means: kept(means),
                ..words::NO_SUCH_CASE
            }
        } else {
            words::NO_SUCH_CASE
        };
        let change = meant.map(|case| self.slip.at_mark(case.as_str()));
        say_with_line(self.slip, help, own_if(change, "The case as it stands in the `enum`."))
    }

    fn an_own_struct(&self, name: &str) -> Option<Found> {
        if !matches!(self.slip.code, "E0609" | "E0560") {
            return self.a_skill_of_an_own_type(name);
        }
        let bare = self.slip.bare();
        let parts = self.slip.sheet.inside_of("struct", name).unwrap_or_default();
        let missing: Vec<&String> = parts.iter().filter(|part| places_of(&bare, part).is_empty()).collect();
        let meant = match missing.as_slice() {
            [only] if self.slip.code == "E0560" && parts.len() > 1 => Some(*only),
            // With one or two letters every name is near.
            _ => parts
                .iter()
                .find(|part| part.len() >= 3 && self.word.len() >= 3 && suggest::slips(part, &self.word) <= 2),
        };
        let help = if (1..=4).contains(&parts.len()) {
            let means = format!(
                "`{name}` is made of {}. `{}` is not among them.",
                in_a_row(&parts),
                self.word
            );
            Help {
                means: kept(means),
                ..words::NO_SUCH_FIELD
            }
        } else {
            words::NO_SUCH_FIELD
        };
        let change = meant.map(|part| self.slip.at_mark(part.as_str()));
        say_with_line(
            self.slip,
            help,
            own_if(change, "The part as it is called in the `struct`."),
        )
    }

    /// What an own type can do is written by whoever wrote the type.
    fn a_skill_of_an_own_type(&self, name: &str) -> Option<Found> {
        let skill = match self.word.as_str() {
            "clone" => Some("Clone"),
            "default" => Some("Default"),
            _ => None,
        };
        if let Some(skill) = skill {
            let change = self.slip.sheet.derive_above(name, skill);
            return say(
                words::OWN_SKILL,
                own_if(change, format!("With this line above it, `{name}` can do it.")),
            );
        }
        if let Some(found) = self.nearly_spelled() {
            return Some(found);
        }
        let word = &self.word;
        let takes = if self.inside().is_empty() { "" } else { "..." };
        let written = if self.is_asked_of_the_type() {
            format!("fn {word}({takes}) -> {name} {{ ... }}")
        } else if takes.is_empty() {
            format!("fn {word}(&self) {{ ... }}")
        } else {
            format!("fn {word}(&mut self, {takes}) {{ ... }}")
        };
        let help = Help {
            title: titled(format!("`{name}` has no `{word}` yet"), words::OWN_HAS_NOT.title),
            try_this: kept_steps(vec![kept(format!("Write it there: `impl {name} {{ {written} }}`."))]),
            ..words::OWN_HAS_NOT
        };
        say(help, Mend::Drop)
    }

    // ------------------------------------------------------------------------- nearly the same

    /// The word the compiler proposes, when it is near enough to be what was meant.
    fn nearly_spelled(&self) -> Option<Found> {
        let proposed = proposed_name(self.slip)?;
        let letters = self.word.chars().count();
        let most = if letters > 4 { 2 } else { 1 };
        let is_near = suggest::slips(&self.word.to_lowercase(), &proposed.to_lowercase()) <= most;
        let help = Help {
            title: titled(format!("It is spelled `{proposed}`"), words::SPELLED.title),
            ..words::SPELLED
        };
        (letters >= 3 && is_near).then(|| say(help, Mend::Keep)).flatten()
    }

    fn nearly_or_its_words(&self, part: &'static str) -> Option<Found> {
        self.nearly_spelled()
            .or_else(|| say(words_of(part, &self.word), Mend::Drop))
    }

    /// What is left: a word that is nearly right, or one that a `use` line brings.
    fn nearly(&self) -> Option<Found> {
        if let Some(found) = self.nearly_spelled() {
            return Some(found);
        }
        let changes = self.slip.fix.map_or(&[][..], |fix| fix.changes.as_slice());
        let brought = match changes {
            [change] => change
                .put
                .trim_start()
                .strip_prefix("use ")
                .and_then(|path| path.split("::").next()),
            _ => None,
        };
        let is_there = |name: &str| name == "core" || project::names(self.slip.sheet.known.text(), name);
        if brought.is_some_and(is_there) {
            return self.slip.to_be_brought_in();
        }
        only(Mend::Drop)
    }
}

#[cfg(test)]
mod tests {
    use super::super::by_hand::{above_main, error, in_main, in_the_loop, lead_to, ByHand};

    /// A line above the loop, and these in it.
    fn made_above(made: &str, code: &str) -> String {
        let code: String = code.lines().map(|line| format!("        {line}\n")).collect();
        in_main(&format!("    {made}\n    loop {{\n{code}    }}\n"))
    }

    /// `door.«is_pressed»()`, asked of a pin that this line makes.
    fn asked_of_a_pin(made: &str, code: &str) -> ByHand {
        let word = code.split(['«', '»']).nth(1).unwrap_or("");
        let message = format!("no method named `{word}` found for struct `liyab::Pin` in the current scope");
        error("E0599", &message, &made_above(made, code)).labels(&["method not found in `liyab::Pin`"])
    }

    #[test]
    fn a_pin_asked_like_a_button_becomes_one() {
        let by_name = "let door = board.input(PIN_A); // the door";
        lead_to(&[
            (
                asked_of_a_pin(by_name, "if door.«is_pressed»() {\n    board.led.on();\n}"),
                &["let mut door = Button::at(board.pin(PIN_A)); // the door"],
            ),
            // All that is asked of it below, in the words of a button.
            (
                asked_of_a_pin(by_name, "if door.«pressed»() {}\nif door.wasPressed() {}\ndoor.wait();"),
                &[
                    "let mut door = Button::at(board.pin(PIN_A)); // the door",
                    "if door.is_pressed() {}",
                    "if door.was_pressed() {}",
                    "door.wait_for_press();",
                ],
            ),
            // With `input_pullup` pressed is low already.
            (
                asked_of_a_pin("let door = board.input_pullup(7);", "if door.«pressed»() {}"),
                &["if door.is_low() {}"],
            ),
            // Whether it was pressed since, a pin cannot tell.
            (
                asked_of_a_pin("let door = board.input_pullup(7);", "if door.«was_pressed»() {}"),
                &["let mut door = Button::at(board.pin(7));"],
            ),
        ]);
    }

    #[test]
    fn the_button_of_the_board_is_there_already() {
        let slip = asked_of_a_pin(
            "let key = board.input(BUTTON);",
            "if key.«is_pressed»() {}\nif key.clicked() {}",
        );
        assert!(!slip.after().contains("key"), "{}", slip.after());
        lead_to(&[(
            slip,
            &["if board.button.is_pressed() {}", "if board.button.was_pressed() {}"],
        )]);
    }

    #[test]
    fn a_pin_stays_a_pin_where_a_button_would_not_do() {
        let pressed = "if door.«is_pressed»() {}";
        lead_to(&[
            // A button cannot be set.
            (
                asked_of_a_pin(
                    "let mut door = board.input(PIN_A);",
                    &format!("{pressed}\ndoor.high();"),
                ),
                &[],
            ),
            // It is handed on to something that wants a pin.
            (
                asked_of_a_pin("let door = board.input(PIN_A);", &format!("{pressed}\nshow(&door);")),
                &[],
            ),
            // On some boards the light or the button of the board has this pin.
            (asked_of_a_pin("let door = board.input(9);", pressed), &[]),
            (asked_of_a_pin("let door = board.output(7);", pressed), &[]),
        ]);
    }

    /// `dht.read().«temperature»`, though `read` may have nothing to give.
    #[test]
    fn a_word_in_the_letters_of_another_language_is_the_same_word() {
        let asked = |kind: &str, lines: &str| {
            let word = lines.split(['«', '»']).nth(1).unwrap_or("");
            let message = format!("no method named `{word}` found for {kind} in the current scope");
            error("E0599", &message, &in_the_loop(lines))
        };
        lead_to(&[
            (
                asked("struct `liyab::Every`", "if blink.«isDue»() {}"),
                &["if blink.is_due() {}"],
            ),
            (
                asked(
                    "enum `Option<T>`",
                    "let Some(screen) = screen.«asMut»() else { continue };",
                ),
                &["let Some(screen) = screen.as_mut() else { continue };"],
            ),
        ]);
        // The brackets are missing where the board is made.
        let sketch = in_the_loop("let bus = board.«i2c»(SDA, SCL);").replace("Board::start()", "Board::start");
        let message =
            "no method named `i2c` found for fn item `fn() -> liyab::Board {liyab::Board::start}` in the current scope";
        assert_eq!(
            error("E0599", message, &sketch).lines(),
            ["let mut board = Board::start();"]
        );
    }

    #[test]
    fn a_word_of_another_part_is_asked_of_that_part() {
        let asked = |kind: &str, lines: &str| {
            let word = lines.split(['«', '»']).nth(1).unwrap_or("");
            let message = format!("no method named `{word}` found for struct `{kind}` in the current scope");
            error("E0599", &message, &in_the_loop(lines))
        };
        lead_to(&[
            (
                asked(
                    "liyab::Board",
                    "let mut buzzer = Buzzer::new(5);\nboard.«tone»(440, 200);",
                ),
                &["buzzer.tone(440, 200);"],
            ),
            // Made as something else, although its name says what it is.
            (
                asked(
                    "liyab::parts::Buzzer",
                    "let mut servo = Buzzer::new(5);\nservo.«turn_to»(90, 500);",
                ),
                &["let mut servo = Servo::new(5);"],
            ),
            // A lamp stays a lamp.
            (
                asked(
                    "liyab::Light",
                    "let mut lamp = Light::at(5);\nif lamp.«is_pressed»() {}",
                ),
                &[],
            ),
            // The light on the board may be meant as well.
            (
                asked("liyab::Board", "let mut lamp = Light::at(5);\nboard.«toggle»();"),
                &["board.led.toggle();"],
            ),
            (
                asked(
                    "liyab::parts::Ultrasonic",
                    "let mut far = Ultrasonic::new(5, 6);\nfar.«getDistance»();",
                ),
                &["far.distance_cm();"],
            ),
        ]);
    }

    fn asked_of_a_reading(sketch: &str) -> ByHand {
        error("E0609", "no field `temperature` on type `Option<Climate>`", sketch).labels(&["unknown field"])
    }

    #[test]
    fn what_needs_a_value_goes_into_the_block_with_it() {
        const DHT: &str = "let mut dht = Dht::dht22(board.pin(PIN_A));";
        const OPENS: &str = "if let Some(reading) = dht.read() {";
        const READ: &str = "let warmth = reading.temperature;";
        let in_a_loop = |below: &str| {
            asked_of_a_reading(&made_above(
                DHT,
                &format!("let warmth = dht.read().«temperature»;\n{below}\nwait_ms(1000);"),
            ))
        };
        lead_to(&[
            (in_a_loop("println!(\"{}\", warmth);"), &[OPENS, READ, "println!(\"{}\", warmth);", "}"]),
            (in_a_loop("println!(\"{warmth}\");"), &[OPENS, READ, "println!(\"{warmth}\");", "}"]),
            // Nothing below needs it, so only the line itself goes in.
            (in_a_loop("board.led.on();"), &[OPENS, READ, "}"]),
            // What stands between two of them goes in too, or it would come at another time.
            (
                in_a_loop("board.led.on();\nprintln!(\"{warmth}\");\nboard.led.off();"),
                &[OPENS, READ, "board.led.on();", "println!(\"{warmth}\");", "}"],
            ),
            // What is made of it is needed in turn.
            (
                in_a_loop("let is_hot = warmth.dec() > 30.0;\nif is_hot {\n    board.led.on();\n} else {\n    board.led.off();\n}"),
                &[
                    OPENS,
                    READ,
                    "let is_hot = warmth.dec() > 30.0;",
                    "if is_hot {",
                    "board.led.on();",
                    "} else {",
                    "board.led.off();",
                    "}",
                ],
            ),
        ]);
    }

    #[test]
    fn a_loop_and_the_last_value_do_not_go_into_a_block() {
        let above = "    let mut dht = Dht::dht22(board.pin(PIN_A));\n    let warmth = dht.read().«temperature»;\n";
        let of_a_function = |last: &str| {
            let function =
                format!("fn warmth(dht: &mut Dht) -> f32 {{\n    let now = dht.read().«temperature»;\n    {last}\n}}");
            asked_of_a_reading(&above_main(&function, "wait_ms(1000);"))
        };
        lead_to(&[
            (
                asked_of_a_reading(&in_main(&format!(
                    "{above}    loop {{\n        println!(\"{{warmth}}\");\n    }}\n"
                ))),
                &[],
            ),
            // The loop needs nothing of it, so it stays where it is.
            (
                asked_of_a_reading(&in_main(&format!(
                    "{above}    println!(\"{{warmth}}\");\n    loop {{}}\n"
                ))),
                &[
                    "if let Some(reading) = dht.read() {",
                    "let warmth = reading.temperature;",
                    "println!(\"{warmth}\");",
                    "}",
                ],
            ),
            (of_a_function("now.dec()"), &[]),
        ]);
        // Asked only when something else is true, it would be asked at another time.
        let asked = "if board.button.is_pressed() && dht.read().«temperature» > 25 {\n    board.led.on();\n}";
        lead_to(&[(asked_of_a_reading(&in_the_loop(asked)), &[])]);
    }

    #[test]
    fn the_plan_of_the_board_is_not_the_board() {
        let asked = |word: &str, sketch: &str| {
            let message =
                format!("no associated item named `{word}` found for struct `liyab::Board` in the current scope");
            error("E0599", &message, sketch).labels(&["associated item not found in `liyab::Board`"])
        };
        let begun = |line: &str| {
            format!("use liyab::prelude::*;\n\n#[entry]\nfn main() -> ! {{\n    {line}\n    loop {{}}\n}}\n")
        };
        lead_to(&[
            (
                asked("Start", &begun("let mut board = Board::«Start»();")).proposes_instead("start"),
                &["let mut board = Board::start();"],
            ),
            (
                asked("new", &begun("let mut board = Board::«new»();")),
                &["let mut board = Board::start();"],
            ),
            (asked("led", &in_the_loop("Board::«led».on();")), &["board.led.on();"]),
            // It runs already, so there is nothing to begin a second time.
            (asked("new", &in_the_loop("let again = Board::«new»();")), &[]),
        ]);
    }
}
