//! Numbers, texts, lists and lines from the computer that are asked for something they do not
//! have: `word.length()`, `list.push(4)`, `start.elapsed()`, `lit.toggle()`.

use super::super::kinds::{bare_kind, fraction_of, size_of};
use super::*;

const OF_A_TEXT: Names = &[
    (&["length", "size", "count"], "len()", "len"),
    (&["indexOf", "index_of", "index"], "find(@)", "find"),
    (
        &["startsWith", "startswith", "begins_with"],
        "starts_with(@)",
        "starts_with",
    ),
    (&["endsWith", "endswith"], "ends_with(@)", "ends_with"),
    (&["includes", "has", "contain"], "contains(@)", "contains"),
    (&["strip"], "trim()", "trim"),
    (&["isEmpty", "empty"], "is_empty()", "is_empty"),
    (&["equalsIgnoreCase"], "eq_ignore_ascii_case(@)", "eq_ignore_ascii_case"),
];
const OF_A_LETTER: Names = &[
    (&["isDigit", "isdigit"], "is_ascii_digit()", "is_ascii_digit"),
    (&["isalpha", "isAlpha", "is_letter"], "is_alphabetic()", "is_alphabetic"),
    (
        &["upper", "toUpperCase", "to_upper"],
        "to_ascii_uppercase()",
        "to_ascii_uppercase",
    ),
    (
        &["lower", "toLowerCase", "to_lower"],
        "to_ascii_lowercase()",
        "to_ascii_lowercase",
    ),
];
const OF_A_LIST: Names = &[
    (&["length", "size", "count"], "len()", "len"),
    (&["sort"], "sort_unstable()", "sort_unstable"),
    (
        &["index", "indexOf", "index_of"],
        "iter().position(|value| *value == @)",
        "position",
    ),
    (&["isEmpty", "empty"], "is_empty()", "is_empty"),
    (&["includes", "has"], "contains(&@)", "contains"),
];
const OF_A_NUMBER: Names = &[
    (&["constrain", "limit"], "clamp(@)", "clamp"),
    (&["powi", "powf", "power"], "pow(@)", "pow"),
    (&["sqrt"], "isqrt()", "isqrt"),
];
const OF_TENTHS: Names = &[
    (
        &["value", "as_f32", "to_f32", "as_float", "float", "get"],
        "dec()",
        "dec",
    ),
    (
        &["round", "floor", "ceil", "trunc", "to_int", "toInt", "as_i32", "int"],
        "whole()",
        "whole",
    ),
];

/// "A number has no word `x`".
fn no_word_here(who: &str, word: &str) -> Help {
    let general = words::NO_WORD_HERE;
    Help {
        title: titled(format!("{who} has no word `{word}`"), general.title),
        ..general
    }
}

impl Question<'_, '_> {
    /// The type behind the name in `let count: i32 = ...`, when the value begins right there.
    fn kind_before(&self) -> Option<String> {
        let before = cut(&self.slip.bare(), 1, self.from);
        let named = before.trim().strip_prefix("let ")?.strip_suffix('=')?;
        named.split_once(':').map(|(_, kind)| kind.trim().to_string())
    }

    /// What is left when no rule knows the word: nearly the right one, or the words that say so.
    fn nearly_or_none(&self, who: &str) -> Option<Found> {
        self.nearly_spelled()
            .or_else(|| say(no_word_here(who, &self.word), Mend::Drop))
    }

    // ---------------------------------------------------------------- a line from the computer

    pub(super) fn a_line(&self) -> Option<Found> {
        const OF_ITS_TEXT: [&str; 20] = [
            "trim",
            "trim_start",
            "trim_end",
            "len",
            "is_empty",
            "contains",
            "starts_with",
            "ends_with",
            "chars",
            "bytes",
            "as_bytes",
            "split",
            "split_whitespace",
            "split_once",
            "strip_prefix",
            "strip_suffix",
            "find",
            "lines",
            "eq_ignore_ascii_case",
            "char_indices",
        ];
        let slip = self.slip;
        let word = self.word.as_str();
        if short(self.kind) != "Line" || slip.sheet.known.makes("Line") {
            return None;
        }
        if self.is_asked_of_the_type() {
            if word != "heard" {
                return say(words::LINE_COMES, Mend::Drop);
            }
            let mend = own(vec![self.over(self.from, slip.column, "")], "It belongs to no type.");
            return say_with_line(slip, words::HEARD_ALONE, mend);
        }
        if slip.code == "E0608" {
            return say(words::LETTER_OF_TEXT, Mend::Drop);
        }
        if matches!(word, "parse" | "to_int" | "toInt") {
            // `unwrap` would stop the program at a line without a number.
            let next = Asked::of(&self.behind()).filter(|next| matches!(next.word.as_str(), "unwrap" | "expect"));
            let to = self.end() + next.as_ref().map_or(0, |next| next.long);
            let (put, says) = if next.is_some() {
                ("number().unwrap_or(0)", "`0` counts when the line holds no number.")
            } else {
                ("number()", "The number, or nothing when the line holds none.")
            };
            let mend = own(vec![self.over(slip.column, to, put)], says);
            return say_with_line(slip, called(words::LINE_HAS_TEXT, word, "number"), mend);
        }
        if OF_ITS_TEXT.contains(&word) {
            let change = self.over(slip.column, slip.column, "text().");
            return say_with_line(
                slip,
                words::LINE_HAS_TEXT,
                own(vec![change], "Asked of the text of the line."),
            );
        }
        if self.is_about_big_letters() {
            return say(words::TEXT_STAYS, Mend::Drop);
        }
        if let Some(call) = calls::in_its_words("Line", &self.asked) {
            let here = call.split('(').next().unwrap_or(&call).to_string();
            let mend = own(vec![self.word_anew(call)], SAME_HERE);
            return say_with_line(slip, called(words::LINE_HAS_TEXT, word, &here), mend);
        }
        if let Some((put, name)) = known_as(OF_A_TEXT, word, self.inside()) {
            let mend = own(vec![self.word_anew(format!("text().{put}"))], SAME_HERE);
            return say_with_line(slip, called(words::LINE_HAS_TEXT, word, name), mend);
        }
        self.nearly_or_its_words("Line")
    }

    fn is_about_big_letters(&self) -> bool {
        const WORDS: [&str; 8] = [
            "to_uppercase",
            "toUpperCase",
            "upper",
            "to_upper",
            "to_lowercase",
            "toLowerCase",
            "lower",
            "to_lower",
        ];
        WORDS.contains(&self.word.as_str())
    }

    // ------------------------------------------------------------------------------- numbers

    pub(super) fn a_number(&self) -> Option<Found> {
        if !matches!(sort_of(self.kind), Sort::Whole | Sort::Fraction) {
            return None;
        }
        if self.slip.code == "E0689" {
            return say(words::NUMBER_NEEDS_KIND, Mend::Keep);
        }
        let rules: [&dyn Fn() -> Option<Found>; 10] = [
            &|| self.the_light_by_its_pin(),
            &|| self.a_pin_by_its_number(),
            &|| self.how_long_ago(),
            &|| self.a_square(),
            &|| self.a_root(),
            &|| self.never_below_zero(),
            &|| self.one_more(),
            &|| self.even_or_odd(),
            &|| self.a_number_in_other_words(),
            &|| self.a_number_as_a_text(),
        ];
        rules.iter().find_map(|rule| rule()).or_else(|| {
            if self.slip.code == "E0610" {
                say(words::NUMBER_HAS_NO_PARTS, Mend::Drop)
            } else {
                self.nearly_or_none("A number")
            }
        })
    }

    /// `LED.on()`: the name in big letters is only the number of the pin.
    fn the_light_by_its_pin(&self) -> Option<Found> {
        let (part, kind, help) = match self.of.as_str() {
            "LED" => ("led", "Light", words::LIGHT_ON_THE_BOARD),
            "BUTTON" => ("button", "Button", words::BUTTON_ON_THE_BOARD),
            _ => return None,
        };
        if self.slip.sheet.known.makes(&self.of) {
            return None;
        }
        let call = calls::in_its_words(kind, &self.asked);
        let change = self
            .slip
            .board()
            .zip(call)
            .map(|(board, call)| self.anew(format!("{board}.{part}.{call}")));
        let says = "The name in big letters is only the number of its pin.";
        say_with_line(self.slip, help, own_if(change, says))
    }

    /// `PIN_A.high()` and `RELAY.high()`: a number does not become a pin by its name.
    fn a_pin_by_its_number(&self) -> Option<Found> {
        const ASKS_A_PIN: [&str; 16] = [
            "on",
            "off",
            "high",
            "low",
            "toggle",
            "is_high",
            "is_low",
            "set_high",
            "set_low",
            "turn_on",
            "turn_off",
            "read",
            "write",
            "set",
            "flip",
            "is_pressed",
        ];
        if !ASKS_A_PIN.contains(&self.word.as_str()) {
            return None;
        }
        things::a_number_asked_like_a_pin(self.slip).or_else(|| say(words::PIN_BY_NUMBER, Mend::Drop))
    }

    /// `start.elapsed()`: how long ago is the difference of two times.
    fn how_long_ago(&self) -> Option<Found> {
        const IN_THOUSANDTHS: [&str; 4] = ["as_millis", "as_ms", "as_milliseconds", "to_millis"];
        if !matches!(self.word.as_str(), "elapsed" | "elapsed_ms" | "elapsed_millis") || !is_a_name(&self.of) {
            return None;
        }
        let next = Asked::of(&self.behind());
        let is_asked_on = next
            .as_ref()
            .is_some_and(|next| !IN_THOUSANDTHS.contains(&next.word.as_str()));
        if is_asked_on {
            return say(words::ELAPSED, Mend::Drop);
        }
        let to = self.end() + next.map_or(0, |next| next.long);
        let made = self.slip.sheet.made(&self.of, self.slip.line);
        let is_fine = made.is_some_and(|made| made.value.starts_with("micro"));
        let clock = if is_fine { "microsec()" } else { "milsec()" };
        let put = self.guarded(format!("{clock} - {}", self.of), to, true);
        let mend = own(vec![self.over(self.from, to, put)], "Now, less the time from before.");
        say_with_line(self.slip, words::ELAPSED, mend)
    }

    /// `side.powi(2)` on a fraction needs no crate: `side * side`.
    fn a_square(&self) -> Option<Found> {
        let is_one = match self.word.as_str() {
            "pow" | "powi" | "powf" | "power" => matches!(self.inside(), "2" | "2.0"),
            "square" | "squared" | "sqr" => self.inside().is_empty(),
            _ => false,
        };
        if !is_one || sort_of(self.kind) != Sort::Fraction || !is_a_name(&self.of) {
            return None;
        }
        let before = cut(&self.slip.bare(), 1, self.from);
        let behind = self.behind();
        let binds_first = before.trim_end().ends_with(['/', '%', '!', '&'])
            || behind.starts_with('.')
            || behind.trim_start().starts_with("as ");
        let square = format!("{} * {}", self.of, self.of);
        let put = if binds_first { format!("({square})") } else { square };
        say_with_line(
            self.slip,
            words::SQUARE,
            own(vec![self.anew(put)], "The value times itself."),
        )
    }

    /// `x.sqrt()` on a fraction comes from a small crate.
    fn a_root(&self) -> Option<Found> {
        const BY_A_PROGRAM: [&str; 22] = [
            "sqrt", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "powi", "powf", "exp", "ln", "log", "log10",
            "log2", "hypot", "round", "floor", "ceil", "trunc", "fract", "invsqrt",
        ];
        if sort_of(self.kind) != Sort::Fraction {
            return None;
        }
        let word = match self.word.as_str() {
            "pow" | "power" if whole_of(self.inside()).is_some() => "powi",
            "pow" | "power" if fraction_of(self.inside()).is_some() => "powf",
            other => other,
        };
        if !BY_A_PROGRAM.contains(&word) {
            return None;
        }
        let mut changes = Vec::new();
        if !self.slip.sheet.has("F32Ext") {
            changes.push(self.slip.sheet.use_line("use micromath::F32Ext;"));
        }
        if word != self.word {
            changes.push(self.slip.at_mark(word));
        }
        if bare_kind(self.kind) == "f64" {
            changes.clear();
        }
        say(
            elsewhere::ROOTS,
            own(changes, "This line brings the word. Liyab fetches the crate by itself."),
        )
    }

    /// `x.abs()` of a number that has no minus.
    fn never_below_zero(&self) -> Option<Found> {
        let has_no_minus = size_of(self.kind).is_some_and(|(_, signed)| !signed);
        if self.word != "abs" || !has_no_minus {
            return None;
        }
        let inside = self.of.strip_prefix('(').and_then(|of| of.strip_suffix(')'));
        let two = inside
            .and_then(|inside| inside.split_once(" - "))
            .filter(|(one, two)| is_one_piece(one) && is_one_piece(two));
        let mend = match two {
            Some((one, two)) => own(
                vec![self.anew(format!("{one}.abs_diff({two})"))],
                "How far the two are apart, whichever is bigger.",
            ),
            None if self.of.contains('-') => Mend::Drop,
            None => own(vec![self.taken_out()], "It has no minus to begin with."),
        };
        say_with_line(self.slip, words::NO_MINUS_NEEDED, mend)
    }

    fn one_more(&self) -> Option<Found> {
        let sign = match self.word.as_str() {
            "increment" | "inc" | "increase" => "+=",
            "decrement" | "decrease" => "-=",
            _ => return None,
        };
        let by = if self.inside().is_empty() { "1" } else { self.inside() };
        let is_all = self.is_the_whole_line() && is_a_name(&self.of);
        let change = is_all.then(|| self.anew(format!("{} {sign} {by}", self.of)));
        say_with_line(self.slip, words::ONE_MORE, own_if(change, "Written with a sign."))
    }

    fn even_or_odd(&self) -> Option<Found> {
        let sign = match self.word.as_str() {
            "is_even" | "isEven" | "even" => "==",
            "is_odd" | "isOdd" | "odd" => "!=",
            _ => return None,
        };
        let put = self.guarded(format!("{} % 2 {sign} 0", self.of), self.end(), false);
        let mend = own(vec![self.anew(put)], "What is left over after dividing by two.");
        say_with_line(self.slip, words::EVEN_OR_ODD, mend)
    }

    fn a_number_in_other_words(&self) -> Option<Found> {
        let (put, name) = known_as(OF_A_NUMBER, &self.word, self.inside())?;
        // The power of a whole number is a whole number too.
        let fits = name != "pow" || whole_of(self.inside()).is_some() || is_a_name(self.inside());
        let change = fits.then(|| self.word_anew(put));
        let help = called(elsewhere::NUMBER_DOES_IT, &self.word, name);
        say_with_line(self.slip, help, own_if(change, SAME_HERE))
    }

    fn a_number_as_a_text(&self) -> Option<Found> {
        let is_one = matches!(
            self.word.as_str(),
            "to_string" | "toString" | "to_owned" | "to_str" | "format"
        );
        is_one.then(|| say(words::NUMBER_TO_TEXT, Mend::Drop)).flatten()
    }

    // --------------------------------------------------------------------------- yes or no

    pub(super) fn a_truth(&self) -> Option<Found> {
        if sort_of(self.kind) != Sort::Truth {
            return None;
        }
        if !matches!(self.word.as_str(), "toggle" | "flip" | "invert" | "switch" | "negate") {
            return self.nearly_or_none("A yes or no");
        }
        let is_all = self.is_the_whole_line() && is_a_name(&self.of);
        let change = is_all.then(|| self.anew(format!("{} = !{}", self.of, self.of)));
        say_with_line(
            self.slip,
            words::FLIPPED,
            own_if(change, "It becomes the opposite of what it is."),
        )
    }

    // ------------------------------------------------------------------------------- lists

    pub(super) fn a_list(&self) -> Option<Found> {
        const GROWS: [&str; 10] = [
            "push",
            "push_back",
            "append",
            "add",
            "insert",
            "pop",
            "remove",
            "extend",
            "clear",
            "resize",
        ];
        const WALKS: [&str; 9] = [
            "rev",
            "enumerate",
            "zip",
            "take",
            "skip",
            "step_by",
            "chain",
            "cycle",
            "for_each",
        ];
        if sort_of(self.kind) != Sort::Row {
            return None;
        }
        let slip = self.slip;
        let word = self.word.as_str();
        let kind = bare_kind(self.kind);
        if kind.starts_with('(') {
            return say(words::FROM_ZERO, Mend::Drop);
        }
        if GROWS.contains(&word) {
            return say(words::ARRAY_STAYS, Mend::Drop);
        }
        if matches!(word, "to_vec" | "join" | "concat") {
            return say(big_library::heap()?, Mend::Drop);
        }
        if let Some((put, name)) = known_as(OF_A_LIST, word, self.inside()) {
            let mend = own(vec![self.word_anew(put)], SAME_HERE);
            return say_with_line(slip, called(words::OTHER_WORD, word, name), mend);
        }
        if matches!(word, "average" | "avg" | "mean") {
            return self.an_average();
        }
        if matches!(word, "sum" | "product") {
            let one = self.one_of_the_list();
            // The sum of small numbers seldom fits into a small number.
            let fits = size_of(one).map_or(sort_of(one) == Sort::Fraction, |(bits, _)| bits > 8);
            let put = match self.kind_before() {
                Some(_) => format!("iter().{word}()"),
                None => format!("iter().{word}::<{one}>()"),
            };
            let change = fits.then(|| self.word_anew(put));
            return say_with_line(
                slip,
                words::WALK_ALONG,
                own_if(change, "From the first value to the last."),
            );
        }
        if WALKS.contains(&word) {
            let change = self.over(slip.column, slip.column, "iter().");
            return say_with_line(
                slip,
                words::WALK_ALONG,
                own(vec![change], "Asked of the one who walks along it."),
            );
        }
        self.nearly_or_none("A list")
    }

    /// The kind of one value of the list, as it is written in a sketch.
    fn one_of_the_list(&self) -> &str {
        let one = bare_kind(self.kind)
            .trim_start_matches('[')
            .split([';', ']'])
            .next()
            .unwrap_or("")
            .trim();
        match one {
            "{integer}" => "i32",
            "{float}" => "f32",
            other => other,
        }
    }

    /// `list.average()`: added up, and shared by how many there are.
    fn an_average(&self) -> Option<Found> {
        let of = &self.of;
        let one = self.one_of_the_list();
        let sum = format!("{of}.iter().sum::<{one}>()");
        let is_known = matches!(one, "i32" | "u32" | "f32") && is_one_piece(of);
        let put = match self.kind_before().as_deref() {
            _ if !is_known => None,
            Some("f32") if one != "f32" => Some(format!("{sum} as f32 / {of}.len() as f32")),
            Some(kind) if kind != one => None,
            _ => Some(format!("{sum} / {of}.len() as {one}")),
        };
        let change = put.map(|put| self.anew(self.guarded(put, self.end(), false)));
        let mend = own_if(change, "All of them added up, shared by how many there are.");
        say_with_line(self.slip, words::WALK_ALONG, mend)
    }

    // ------------------------------------------------------------------------------- texts

    pub(super) fn a_text(&self) -> Option<Found> {
        match sort_of(self.kind) {
            Sort::Text => {}
            Sort::Letter => return self.a_letter(),
            _ => return None,
        }
        let rules: [&dyn Fn() -> Option<Found>; 7] = [
            &|| self.a_copy_of_a_text(),
            &|| self.the_same_text(),
            &|| self.a_piece_of_a_text(),
            &|| self.a_text_as_a_number(),
            &|| self.a_value_in_a_text(),
            &|| self.a_text_in_other_words(),
            &|| self.a_text_that_changes(),
        ];
        rules
            .iter()
            .find_map(|rule| rule())
            .or_else(|| self.nearly_or_none("A text"))
    }

    fn a_letter(&self) -> Option<Found> {
        let Some((put, name)) = known_as(OF_A_LETTER, &self.word, self.inside()) else {
            return self.nearly_or_none("A letter");
        };
        let mend = own(vec![self.word_anew(put)], SAME_HERE);
        say_with_line(self.slip, called(words::OTHER_WORD, &self.word, name), mend)
    }

    /// `"Lia".to_string()`: the text is there already.
    fn a_copy_of_a_text(&self) -> Option<Found> {
        const COPIES: [&str; 6] = ["to_string", "to_owned", "into_string", "toString", "to_str", "c_str"];
        if !COPIES.contains(&self.word.as_str()) {
            return None;
        }
        let is_handed_on = self.behind().trim_start().starts_with([';', ')', ',']);
        let changes_later = self.slip.source.trim_start().starts_with("let mut ");
        let change = (is_handed_on && !changes_later).then(|| self.taken_out());
        say_with_line(
            self.slip,
            words::TEXT_STAYS,
            own_if(change, "The text is there already."),
        )
    }

    fn the_same_text(&self) -> Option<Found> {
        if !matches!(self.word.as_str(), "equals" | "is_equal" | "isEqual") || self.inside().is_empty() {
            return None;
        }
        let put = self.guarded(format!("{} == {}", self.of, self.inside()), self.end(), false);
        let mend = own(vec![self.anew(put)], "The letters of both are compared.");
        say_with_line(self.slip, elsewhere::SAME_TEXT, mend)
    }

    /// `word.charAt(0)` and `word.substring(0, 2)`.
    fn a_piece_of_a_text(&self) -> Option<Found> {
        let handed = self.handed();
        let are_places = handed
            .iter()
            .all(|value| is_a_name(value) || whole_of(value).is_some_and(|number| number >= 0));
        match (self.word.as_str(), handed.as_slice()) {
            ("charAt" | "char_at", [place]) => {
                // What comes back may be nothing, so only `{:?}` can show it.
                let is_shown = are_places && self.slip.source.contains("{:?}");
                let change = is_shown.then(|| self.word_anew(format!("chars().nth({place})")));
                say_with_line(
                    self.slip,
                    words::LETTER_OF_TEXT,
                    own_if(change, "The letter, or nothing when the text is shorter."),
                )
            }
            ("substring" | "substr" | "slice" | "mid", places) => {
                let piece = match places {
                    [first] => Some(format!("{first}..")),
                    [first, last] if matches!(self.word.as_str(), "substring" | "slice") => {
                        Some(format!("{first}..{last}"))
                    }
                    _ => None,
                };
                let put = piece
                    .filter(|_| are_places)
                    .map(|piece| format!("&{}[{piece}]", self.of));
                let change = put.map(|put| self.anew(self.guarded(put, self.end(), true)));
                say_with_line(
                    self.slip,
                    words::PIECE_OF_TEXT,
                    own_if(change, "The same letters, lent out."),
                )
            }
            _ => None,
        }
    }

    fn a_text_as_a_number(&self) -> Option<Found> {
        let (kind, nothing) = match self.word.as_str() {
            "toInt" | "to_int" | "atoi" | "to_integer" | "int" => ("i32", "0"),
            "toFloat" | "to_float" | "atof" | "float" => ("f32", "0.0"),
            _ => return None,
        };
        let put = match self.kind_before() {
            Some(_) => format!("parse().unwrap_or({nothing})"),
            None => format!("parse::<{kind}>().unwrap_or({nothing})"),
        };
        let mend = own(
            vec![self.word_anew(put)],
            format!("`{nothing}` counts when the text is no number."),
        );
        say_with_line(self.slip, elsewhere::TEXT_TO_NUMBER, mend)
    }

    /// `"{} cm".format(5)`, as Python has it.
    fn a_value_in_a_text(&self) -> Option<Found> {
        if self.word != "format" {
            return None;
        }
        let slip = self.slip;
        let (shape, values) = (&self.of, self.inside());
        let is_all = slip.source.trim() == format!("println!(\"{{}}\", {shape}.format({values}));");
        let line = format!("{}println!({shape}, {values});", set_in_of(slip.source));
        let change = is_all.then(|| slip.sheet.line_anew(slip.line, &line));
        say_with_line(
            slip,
            elsewhere::IN_TEXT,
            own_if(change, "The text stands first, its values behind it."),
        )
    }

    fn a_text_in_other_words(&self) -> Option<Found> {
        let word = self.word.as_str();
        if matches!(word, "isdigit" | "isDigit" | "isnumeric" | "is_numeric" | "isNumeric") {
            let put = "chars().all(|letter| letter.is_ascii_digit())";
            let mend = own(vec![self.word_anew(put)], "True when every letter is a digit.");
            return say_with_line(self.slip, words::LETTERS_ONE_BY_ONE, mend);
        }
        let (put, name) = known_as(OF_A_TEXT, word, self.inside())?;
        let mend = own(vec![self.word_anew(put)], SAME_HERE);
        say_with_line(self.slip, called(words::OTHER_WORD, word, name), mend)
    }

    /// `word.push_str("b")` and `word.to_uppercase()`: a new text would need a heap.
    fn a_text_that_changes(&self) -> Option<Found> {
        const CHANGES: [&str; 9] = [
            "replace", "push_str", "push", "insert", "repeat", "concat", "append", "join", "remove",
        ];
        if self.is_about_big_letters() {
            let turned = if self.word.to_lowercase().contains("upper") {
                "to_ascii_uppercase"
            } else {
                "to_ascii_lowercase"
            };
            let step =
                format!("Letter by letter: `for letter in word.chars() {{ print!(\"{{}}\", letter.{turned}()); }}`.");
            let steps = kept_steps(vec![kept(step), words::TEXT_STAYS.try_this[1]]);
            return say(
                Help {
                    try_this: steps,
                    ..words::TEXT_STAYS
                },
                Mend::Drop,
            );
        }
        CHANGES
            .contains(&self.word.as_str())
            .then(|| say(words::TEXT_STAYS, Mend::Drop))
            .flatten()
    }

    // ------------------------------------------------------------------------- 23.4 as `Tenths`

    pub(super) fn tenths(&self) -> Option<Found> {
        if sort_of(self.kind) != Sort::Tenths {
            return None;
        }
        let Some((put, name)) = known_as(OF_TENTHS, &self.word, self.inside()) else {
            return say(words::TENTHS, Mend::Drop);
        };
        let says = if name == "dec" {
            "The value with its fraction."
        } else {
            "The value without its tenths."
        };
        say_with_line(self.slip, words::TENTHS, own(vec![self.word_anew(put)], says))
    }
}
