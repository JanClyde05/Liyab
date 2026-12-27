//! Small pieces of a program: "find the lowest number in the list", "count down from ten", "write a function that adds two numbers".
//!
//! Round 24, 27 December 2026. Of 1,300 wishes that no program was put together for, one in seven asks for no part at all: a sum, a
//! loop, a function, a check. `answers/pieces.toml` has some hundred of them, each with what it prints, and `tools/lia_pieces.py` runs
//! every one. The numbers of the wish are put in, and as with every wish it is given only when each word of the request is known.

use super::*;

/// What the numbers of a wish are for.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Takes {
    /// The piece takes none.
    #[default]
    Nothing,
    /// "Five numbers" are so many. Three or more are the row itself.
    Many,
    One,
    /// "From 10 to 20", and "up to 20" is the second of them.
    Two,
    /// "Ten numbers between 1 and 50".
    Three,
}

#[derive(Deserialize)]
struct Piece {
    name: String,
    title: String,
    ways: String,
    #[serde(default)]
    unless: String,
    #[serde(default)]
    beside: String,
    #[serde(default)]
    takes: Takes,
    /// Where both are named, `from` comes first: "inches to cm" and "cm to inches" are two pieces.
    #[serde(default)]
    from: String,
    #[serde(default)]
    into: String,
    /// Numbers that may be said and change nothing: the "two" of "add two numbers".
    #[serde(default)]
    counts: String,
    #[serde(default)]
    first: u32,
    #[serde(default)]
    last: u32,
    /// "First" where a single number is {a} and not {b}, and "of" where it is {a} only behind that word.
    #[serde(default)]
    single: String,
    /// "A struct for a book": behind this word anything may stand, for the names in the piece are examples anyway.
    #[serde(default)]
    open: String,
    lines: String,
    told: String,
    lesson: String,
    #[serde(default)]
    see: Vec<String>,
    /// What it prints with the numbers that stand in the file.
    shows: String,
}

#[derive(Deserialize)]
struct Table {
    piece: Vec<Piece>,
}

fn table() -> &'static [Piece] {
    static READ: OnceLock<Table> = OnceLock::new();
    &READ.get_or_init(|| toml::from_str(include_str!("../../../answers/pieces.toml")).expect("answers/pieces.toml can be read")).piece
}

/// The row that stands for "some numbers", from its beginning.
const ROW: [i64; 20] = [12, 7, 31, 5, 18, 24, 3, 40, 9, 15, 27, 2, 36, 11, 20, 6, 33, 14, 29, 8];

/// Words of a request for a program that say nothing of which one.
const AROUND: &str = "number numbers value values integer integers variable variables of from to and or then for in on with using use a the that which is are \
    this these those them it some any given my print prints printed printing show shows display displays result results answer output outputs console \
    serial monitor terminal rust code find finds finding get gets calculate calculates calculating compute computes work out figure create make write \
    give gives return returns program programs example examples beginner exercise line lines list lists array arrays loop loops \
    here there script routine snippet user input provided provide x y any whole entire see tell tells says say take takes taking given handed \
    their its single identify inside slowly block ints as true false they made tool port math content contents unsigned floating point float representation done";
/// The same for a piece that works on a row of numbers.
const OF_A_ROW: &str = "list lists array arrays row all both range readings reading inputs measurements samples items elements entries scores marks grades ages \
    prices together order among a b c inside element item entry new";
/// With one of these it asks for an explanation, or something is wrong.
const ASKS: &str = "not dont doesnt wont cant cannot didnt isnt no why what whats where whose does did wrong error errors problem problems broken stuck still \
    fails fail instead means meaning vs versus better best faster explain";

/// What changes nothing in a request, or is another word for the same.
const LEFT_OUT: [(&str, &str); 23] = [
    (" or not ", " "),
    (" when dividing ", " dividing "),
    (" when divided ", " divided "),
    (" which one ", " which "),
    (" one in ", " in "),
    (" and then stop ", " "),
    (" and stop there ", " "),
    (" and stop ", " "),
    (" then stop now ", " "),
    (" then stop ", " "),
    (" then print done ", " "),
    (" then show done ", " "),
    // Whose readings they are changes nothing in how they are added up.
    (" sensor readings ", " readings "),
    (" sensor values ", " values "),
    (" moisture values ", " values "),
    (" temperature readings ", " readings "),
    (" temperature values ", " values "),
    (" light readings ", " readings "),
    (" stored times ", " numbers "),
    (" key value ", " "),
    (" vector ", " list "),
    (" vec ", " list "),
    (" vectors ", " lists "),
];

/// The numbers of a wish, as a piece takes them.
struct Filled {
    row: Vec<i64>,
    a: u32,
    b: u32,
}

impl Filled {
    fn of(piece: &Piece) -> Self {
        Self { row: ROW[..5].to_vec(), a: piece.first, b: piece.last }
    }

    fn put_into(&self, text: &str) -> String {
        let row = self.row.iter().map(i64::to_string).collect::<Vec<_>>().join(", ");
        text.replace("{list}", &format!("[{row}]"))
            .replace("{n}", &self.row.len().to_string())
            .replace("{a}", &self.a.to_string())
            .replace("{b}", &self.b.to_string())
    }
}

/// A number as it is said here: "by twos", "to the third power", "cubed".
fn said_number(word: &str) -> Option<f64> {
    const OTHERS: [(&str, f64); 18] = [
        ("twos", 2.0),
        ("threes", 3.0),
        ("fours", 4.0),
        ("fives", 5.0),
        ("tens", 10.0),
        ("squared", 2.0),
        ("cubed", 3.0),
        ("twice", 2.0),
        ("2nd", 2.0),
        ("3rd", 3.0),
        ("third", 3.0),
        ("fourth", 4.0),
        ("fifth", 5.0),
        ("sixth", 6.0),
        ("seventh", 7.0),
        ("eighth", 8.0),
        ("ninth", 9.0),
        ("tenth", 10.0),
    ];
    number(word).or_else(|| OTHERS.iter().find(|(other, _)| *other == word).map(|(_, value)| *value))
}

/// Whether one of the words is there. "up_to" are two of them in a row.
fn says(list: &str, words: &[String]) -> bool {
    let in_a_row = |phrase: &str| {
        let parts: Vec<&str> = phrase.split('_').collect();
        words.windows(parts.len()).any(|window| window.iter().zip(&parts).all(|(word, part)| word == part))
    };
    list.split_ascii_whitespace().any(|word| match word {
        // Any number at all.
        "#" => words.iter().any(|said| said_number(said).is_some()),
        phrase if phrase.contains('_') => in_a_row(phrase),
        word => words.iter().any(|said| said == word),
    })
}

/// The same for a whole way: every group has to be there.
fn is_asked_for(ways: &str, words: &[String]) -> bool {
    ways.split('|').any(|way| way.split(" + ").all(|group| says(group, words)))
}

fn filled(piece: &Piece, words: &[String]) -> Option<Filled> {
    let mut said: Vec<(usize, u32)> = Vec::new();
    for (at, word) in words.iter().enumerate() {
        // "Two squared" has two numbers, and "the square of a number" none.
        let value = if piece.takes == Takes::Nothing || belongs(word, &piece.ways, &piece.beside) && number(word).is_none() && piece.takes != Takes::Two { number(word) } else { said_number(word) };
        if let Some(value) = value {
            let is_whole = value.fract() == 0.0 && (0.0..=1_000_000.0).contains(&value);
            said.push((at, is_whole.then_some(value as u32)?));
        }
    }
    // "The rest of two numbers" names no number yet, and in "seven in a list of fifty values" the second one says how long the list is.
    const COUNTED: &str = "numbers values integers variables items elements names words texts strings lists arrays inputs readings measurements entries";
    let counts = |at: usize| words[at + 1..].iter().take(2).any(|next| is_in(next, COUNTED));
    match piece.takes {
        Takes::Nothing => said.retain(|(at, _)| !counts(*at)),
        Takes::One | Takes::Two if said.len() > 1 => said.retain(|(at, _)| !counts(*at)),
        Takes::One | Takes::Two => said.retain(|(at, value)| *value > 3 || !counts(*at)),
        Takes::Many | Takes::Three => {}
    }
    let ignored: Vec<u32> = piece.counts.split_ascii_whitespace().filter_map(|count| count.parse().ok()).collect();
    let numbers: Vec<u32> = said.iter().map(|(_, value)| *value).filter(|value| !ignored.contains(value)).collect();
    let mut filled = Filled::of(piece);
    let is_so = match (piece.takes, numbers.as_slice()) {
        (_, []) => true,
        (Takes::Nothing, _) => false,
        (Takes::Many, [many]) => {
            filled.row = ROW.get(..*many as usize)?.to_vec();
            (2..=20).contains(many)
        }
        (Takes::Many, row) => {
            filled.row = row.iter().map(|value| i64::from(*value)).collect();
            row.len() <= 20
        }
        (Takes::One, [one]) => {
            filled.a = *one;
            true
        }
        (Takes::Two, [one]) => {
            // "Count down from 30" says where it begins, and "count to 30" where it ends.
            let at = said.iter().find(|(_, value)| value == one).map_or(0, |(at, _)| *at);
            let before = if at > 0 { words[at - 1].as_str() } else { "" };
            let is_the_first = match piece.single.as_str() {
                "first" => before != "of",
                "of" => before == "of",
                "always" => true,
                _ => before == "from",
            };
            if is_the_first { filled.a = *one } else { filled.b = *one }
            true
        }
        (Takes::Two, [one, other]) => {
            (filled.a, filled.b) = (*one, *other);
            true
        }
        // "Ten numbers between 1 and 50", "ten numbers under 50".
        (Takes::Three, [many, last] | [many, 0 | 1, last]) => {
            (filled.a, filled.b) = (*many, *last);
            true
        }
        _ => false,
    };
    // A loop of a million lines is nobody's wish.
    let goes_round = piece.lines.contains("for ") || piece.lines.contains("while ");
    let is_too_long = goes_round && piece.takes != Takes::Many && filled.a.max(filled.b) > 10_000 && !piece.lines.contains("rest");
    (is_so && !is_too_long).then_some(filled)
}

/// "From inches to cm", "cm from inches", "from big to small": whether it goes the way of this piece.
fn goes_that_way(piece: &Piece, words: &[String]) -> bool {
    let place = |list: &str| words.iter().position(|word| is_in(word, list));
    let (Some(from), Some(into)) = (place(&piece.from), place(&piece.into)) else { return true };
    from < into || words[from - 1] == "from"
}

/// Whether every word is known. "A struct for a book" has one that is not, and there it does no harm: up to six of them behind the
/// word that opens it. For a struct the next word has to lead to them, or it would be "struct padding".
fn is_understood(piece: &Piece, words: &[String], is_known: &dyn Fn(&String) -> bool) -> bool {
    let strange: Vec<usize> = (0..words.len()).filter(|at| !is_known(&words[*at])).collect();
    let Some(first) = strange.first() else { return true };
    let Some(key) = words.iter().position(|word| is_in(word, &piece.open)) else { return false };
    let is_led_to = piece.open == "word" || words.get(key + 1).is_some_and(|next| is_in(next, "for with of to that called named which holding"));
    *first > key && is_led_to && strange.len() <= 6
}

/// A board, a sketch or a project is where a piece goes, and never what is added or sorted.
fn is_about_the_project(plainer: &str) -> bool {
    const WHAT: &str = "board boards sketch sketches project projects library libraries crate crates";
    let words: Vec<&str> = plainer.split_ascii_whitespace().collect();
    words.iter().enumerate().any(|(at, word)| {
        let leads = words[..at].iter().rev().find(|before| !is_in(before, "my the a this our"));
        is_in(word, WHAT) && !leads.is_some_and(|before| is_in(before, "for on in"))
    })
}

/// The piece that a request asks for, where every word of it is known, and its numbers.
fn wanted(question: &str) -> Option<(&'static Piece, Filled)> {
    if question.len() > 160 || question.contains(['`', '{', '=', ';', '<']) {
        return None;
    }
    // "Or not" adds nothing, and "when dividing" is no moment.
    let mut plainer = format!(" {} ", question.to_lowercase().trim_end_matches(['.', '!', '?', ' ']));
    for (long, short) in LEFT_OUT {
        plainer = plainer.replace(long, short);
    }
    if is_about_the_project(&plainer) {
        return None;
    }
    let question = &plainer;
    let words = words_in(question);
    let line = format!(" {} ", words.join(" "));
    // "On the display" is a part, and "display the sum" an order.
    let is_on_a_display = [" on the display ", " on a display ", " on my display ", " to the display "].iter().any(|there| line.contains(there));
    let first = words.first().map(String::as_str).unwrap_or_default();
    let tells = is_in(first, "the my this") && has("is are has", &words);
    // "Is 97 a prime number" has the number in it, and what is asked is a check.
    let is_a_check = first == "is" && words.get(1).is_some_and(|second| number(second).is_some()) && has("prime even odd divisible leap", &words);
    let asks = (is_in(first, "is are was were will has my it which should") && !is_a_check) || line.starts_with(" how is ") || line.starts_with(" how are ") || tells;
    // In a wish "if" and "when" are one word. Here "check if it is even" is a piece, and "when it is even" is none.
    let said = wires::plain(question);
    if words.is_empty() || words.len() > 24 || has(ASKS, &words) || has("when whenever", &said) || is_on_a_display || asks {
        return None;
    }
    let words_of_both: Vec<String> = words.iter().chain(&said).cloned().collect();
    let is_known = |piece: &Piece, word: &String| {
        let is_of_a_row = piece.takes == Takes::Many && is_in(word, OF_A_ROW);
        let word = if word == "when" { "if" } else { word.as_str() };
        let is_a_number = said_number(word).is_some();
        is_a_number || is_in(word, ASK) || is_in(word, AROUND) || is_of_a_row || word == "if" || belongs(word, &piece.ways, &piece.beside)
    };
    let fits = |piece: &&Piece| {
        let is_meant = is_asked_for(&piece.ways, &words_of_both) && !says(&piece.unless, &words_of_both) && goes_that_way(piece, &words);
        is_meant && is_understood(piece, &words, &|word| is_known(piece, word))
    };
    let (piece, mut filled) = table().iter().filter(fits).find_map(|piece| Some((piece, filled(piece, &words)?)))?;
    // "Count from 10 to 1" goes down, and "a number between 20 and 10" is one between 10 and 20.
    if piece.takes == Takes::Two && filled.a > filled.b && piece.lines.contains("{a}..={b}") {
        if piece.name == "counting up" {
            return Some((table().iter().find(|piece| piece.name == "counting down")?, filled));
        }
        (filled.a, filled.b) = (filled.b, filled.a);
    }
    // "To 50 in steps of 5", and "in steps of 5 to 50".
    if piece.name == "counting in steps" && filled.a > filled.b {
        (filled.a, filled.b) = (filled.b, filled.a);
    }
    let goes_nowhere = piece.takes == Takes::Two && filled.a == filled.b && piece.lines.contains("..") || (piece.name == "counting in steps" && filled.a == 0);
    (!goes_nowhere).then_some((piece, filled))
}

pub(super) fn answer(question: &str) -> Option<Answer> {
    let (piece, filled) = wanted(question)?;
    let title = [(" 1 decimal places", " 1 decimal place"), (" 1 rows", " 1 row"), (", 1 times", ", once"), (" 1 times", " once")]
        .iter()
        .fold(format!(" {}", filled.put_into(&piece.title)), |title, (many, one)| title.replace(many, one));
    let mut answer = begun(title.trim(), "wish-piece").in_the_manner(Manner::Code);
    answer.also = filled.put_into(&piece.told);
    answer.more = filled.put_into(piece.lines.trim_matches('\n'));
    answer.put = true;
    answer.lesson = Some(&piece.lesson);
    answer.related = piece.see.iter().filter_map(|id| answers::find(id)).map(|note| (note.title.clone(), note.title.clone())).collect();
    Some(answer)
}

/// Every piece with the numbers that stand in the file: its name, its lines, and what they print.
pub(crate) fn to_run() -> impl Iterator<Item = (String, String, String)> {
    table().iter().map(|piece| {
        let filled = Filled::of(piece);
        (piece.name.clone(), filled.put_into(piece.lines.trim_matches('\n')), piece.shows.trim_matches('\n').to_string())
    })
}

/// One program of every kind, for whoever builds them.
pub(super) fn every_kind() -> Vec<(String, String)> {
    to_run().map(|(name, lines, _)| (format!("piece: {name}"), lines)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_piece_is_written_with_the_numbers_of_the_wish() {
        let mut wrong = Vec::new();
        for (question, title, piece) in [
            ("find the lowest number in the array", "The lowest of 5 numbers", "if number < lowest {"),
            ("find the highest value among these four readings", "The highest of 4 numbers", "[12, 7, 31, 5]"),
            ("calculate the average of three values", "The average of 3 numbers", "[12, 7, 31]"),
            ("sum all the numbers in the array", "The sum of 5 numbers", "numbers.iter().sum()"),
            ("add 5, 8 and 21 together", "The sum of 3 numbers", "[5, 8, 21]"),
            ("find the min and max values", "The highest and the lowest of 5 numbers", "lowest.min(number)"),
            ("sort the list from big to small", "5 numbers, the largest first", "other.cmp(one)"),
            ("sort the numbers in the list from low to high", "5 numbers, the smallest first", "sort_unstable()"),
            ("sort a list of names by length", "Names sorted by their length", "name.len()"),
            ("sort the list of names by alphabet", "Names from A to Z", "names.sort_unstable()"),
            ("write a loop that counts to ten", "Counting from 1 to 10", "1..=10"),
            ("count from 5 to 25", "Counting from 5 to 25", "5..=25"),
            ("count from 10 to 1", "Counting down from 10 to 1", "(1..=10).rev()"),
            ("count down from ten to zero", "Counting down from 10 to 0", "(0..=10).rev()"),
            ("countdown from thirty", "Counting down from 30 to 0", "(0..=30).rev()"),
            ("make a range from zero to fifty", "Counting from 0 to 50", "0..=50"),
            ("please write a function to add two numbers", "A function that adds two numbers", "fn add("),
            ("make a function that multiplies two numbers", "A function that multiplies two numbers", "first * second"),
            ("can you make a function that adds", "A function that adds two numbers", "fn add("),
            ("show me the sum of these list", "The sum of 5 numbers", "sum"),
            ("generate a random integer between one ten", "A random number from 1 to 10", "random(10 - 1 + 1)"),
            ("generate ten random numbers between one and one hundred", "10 random numbers, each from 1 to 100", "0..10"),
            ("generate a random integer under fifty", "A random number from 1 to 50", "random(50 - 1 + 1)"),
            ("convert 24 inches to cm", "24 inches in centimeters", "24 as f32"),
            ("convert 24 cm to inches", "24 centimeters in inches", "/ 2.54"),
            ("convert celsius to fahrenheit for me", "25 degrees Celsius in Fahrenheit", "celsius * 1.8"),
            ("get celsius from fahrenheit", "98 degrees Fahrenheit in Celsius", "/ 1.8"),
            ("sort the numbers from small to big", "5 numbers, the smallest first", "sort_unstable()"),
            ("sort from highest to lowest", "5 numbers, the largest first", "other.cmp(one)"),
            ("make a list of numbers from one to ten", "Counting from 1 to 10", "1..=10"),
            ("check if a number is even or odd", "Is 7 even or odd?", "number % 2 == 0"),
            ("write a program to print the multiplication table of 9", "The times table of 9", "times * 9"),
            ("fizzbuzz in rust", "FizzBuzz up to 15", "(0, 0)"),
            ("is 91 a prime number", "Is 91 a prime number?", "is_prime(91)"),
            ("is 12 even", "Is 12 even or odd?", "let number = 12;"),
            ("print the first 20 prime numbers", "The prime numbers up to 20", "2..=20"),
            ("add two numbers together and print", "Two numbers added", "first + second"),
            ("compare two text strings for match", "Two texts compared", "eq_ignore_ascii_case"),
            ("convert decimal 200 to binary", "200 in binary, octal and hex", "let number = 200;"),
            ("make a simple calculator", "A small calculator", "fn calculate("),
            ("count how many times ten appears", "How often 10 is in the list", "**number == 10"),
            ("make a copy of this array", "A copy of a list", "let mut copy = numbers;"),
            ("reverse the order of this list", "A row of 5 numbers, turned round", "numbers.reverse()"),
            ("sort this list in reverse order", "5 numbers, the largest first", "other.cmp(one)"),
            ("check if a list is sorted in ascending order", "Is the list in order?", "is_sorted"),
            ("print stars in a pyramid shape", "A pyramid of stars, 4 rows high", "2 * row"),
            ("nested loop to make a grid", "A loop within a loop", "row * column"),
            ("loop until the count hits twelve", "Leaving a loop at 12", "number == 12"),
            ("count by twos until we hit fifty", "From 0 to 50 in steps of 2", "step_by(2)"),
            ("make a program that counts by two until it hits twenty", "From 0 to 20 in steps of 2", "step_by(2)"),
            ("print numbers in steps of two", "From 0 to 50 in steps of 2", "step_by(2)"),
            ("join these three words with a dash in between", "Words with a sign between them", "enumerate()"),
            ("grab the number out of this text string", "The number within a text", "find_map"),
            ("count how many times the word robot appears", "How often a word is in a text", "matches("),
            ("make the whole text lowercase", "A text in small letters", "to_ascii_lowercase"),
            ("make this text all caps please", "A text in capital letters", "to_ascii_uppercase"),
            ("find the remainder when dividing by three", "What is left when 17 is divided by 3", "17 % 3"),
            ("extract the digits from this number", "The digits of 4711, one by one", "pow(place)"),
            ("calculate twenty percent of fifty dollars", "20 percent of 50", "/ 100.0"),
            ("calculate fifteen percent of my total", "15 percent of 80", "/ 100.0"),
            ("find the remainder of thirty seven", "What is left when 37 is divided by 5", "37 % 5"),
            ("calculate the remainder of two numbers divided", "What is left when 17 is divided by 5", "17 % 5"),
            ("write code to print the square of numbers one to five", "The squares of the numbers up to 5", "1..=5"),
            ("write a function to calculate five to the third power", "A function for a power", "power(5, 3)"),
            ("make a struct to hold the width and height of a box", "A struct with a method", "struct Student"),
            ("create an enum for light switch states", "An enum and a match", "enum Light"),
            ("give me an if with two conditions", "An if with two conditions", "&&"),
            ("write code to test if a number is prime or not", "Is 97 a prime number?", "is_prime(97)"),
            ("output the hex value of two hundred fifty five", "255 in binary, octal and hex", "let number = 255;"),
            ("round this float to two decimal places", "A number with 2 decimal places", "{:.2}"),
            ("round the float to one decimal", "A number with 1 decimal place", "{:.1}"),
            ("write a function that takes two numbers and returns their sum", "A function that adds two numbers", "fn add("),
            ("add five to every number now", "5 added to every number of the list", "+= 5"),
            ("how do i define a struct that holds all my robot parts", "A struct with a method", "struct Student"),
            ("show how to use a struct", "A struct with a method", "struct Student"),
            ("create a greeting function for the board", "A function that greets somebody", "fn greet("),
            ("How do I convert decimal to octal?", "42 in binary, octal and hex", "{:o}"),
            ("convert hex to decimal", "A number out of hex digits", "16)"),
            ("how do i add numbers together", "The sum of 5 numbers", "sum()"),
            ("sum of the first 100 numbers", "The sum of the numbers from 1 to 100", "1..=100"),
            ("find the sum of all my sensor readings", "The sum of 5 numbers", "sum()"),
            ("sum list of ints return total", "The sum of 5 numbers", "sum()"),
            ("write a block that finds the biggest number in a list", "The highest of 5 numbers", "number > highest"),
            ("add the new number to the list", "A list that numbers are added to", "numbers[many] = new"),
            ("make a list of three fruit names", "A list of names, printed one by one", "for name in names"),
            ("give me a list of these five names", "A list of names, printed one by one", "for name in names"),
            ("make a list of names and keep them sorted", "Names from A to Z", "names.sort_unstable()"),
            ("join two arrays into one list", "Two lists, one behind the other", "copy_from_slice"),
            ("join these three words into a sentence", "Words with a sign between them", "enumerate()"),
            ("make a variable to store the count", "A value with a name", "let mut count = 0;"),
            ("loop over array and print", "A list of 5 numbers, printed one by one", "for number in numbers"),
            ("filter values above cutoff", "Only the numbers above 10", "filter"),
            ("loop the pattern three times", "Something done 3 times", "1..=3"),
            ("create for loop over range values", "Counting from 1 to 10", "1..=10"),
            ("count occurrences of 0 print", "How often 0 is in the list", "== 0"),
            ("check value is even print", "Is 7 even or odd?", "% 2"),
            ("count how many times the number seven appears in a list of fifty values", "How often 7 is in the list", "== 7"),
            ("count down from five and stop there", "Counting down from 5 to 0", "(0..=5).rev()"),
            ("help me compare two numbers to see which one is bigger", "Two numbers compared", "first > second"),
            ("make a function to find the mean", "A function that gives the average of three", "fn average("),
            ("sort a list of twelve names into alphabetical order", "Names from A to Z", "names.sort_unstable()"),
            ("remove duplicates from a vector of numbers", "A list without its doubles", "numbers[place - 1]"),
        ] {
            match answer(question) {
                None => wrong.push(format!("{question}: nothing")),
                Some(told) if told.title != title => wrong.push(format!("{question}: {}", told.title)),
                Some(told) if !told.more.contains(piece) => wrong.push(format!("{question}: {piece}\n{}", told.more)),
                Some(_) => {}
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    #[test]
    fn what_wants_a_part_or_an_explanation_is_no_piece() {
        let mut taken = Vec::new();
        for question in [
            "how does a for loop work",
            "what is an average",
            "why does my loop never end",
            "show the sum on the oled",
            "count down from 10 and beep",
            "count the button presses",
            "show the average of the sensor",
            "print the highest temperature",
            "is it even",
            "sort the mail",
            "make a list of my favorite songs on the sd card",
            "blink five times",
            "turn the servo from 0 to 180",
            "what is the difference between a struct and an enum",
            "show the time on the display",
            "make a calculator with a keypad",
            "count to ten on the tm1637",
            "random blinking light",
            "power supply",
            "reverse the motor",
            "find the i2c address",
            "print the ip address",
            // What was misread among 125,000 collected questions.
            "how do i define a class for this motor controller",
            "rust project structure for beginner",
            "how do i share a struct between main and interrupt",
            "can a struct have another struct inside it?",
            "Memory size of structs?",
            "should i use structs for sensors",
            "how to fix usb enumeration",
            "How to match enum variants dynamically in Rust?",
            "How to get number from board",
            "how to check variable value in the loop",
            "How to use a variable inside the loop",
            "the code stop at loop",
            "How to check if the variable is hex or decimal.",
            "how to convert float to binary",
            "how to make the board show up in the list",
            "show port list please",
            "How do I add a new board to the list",
            "rust for total beginner help",
            "Can you add it to the project",
            "how to add my own code to project",
            "how do I add rust to this program",
            "how do i add two sketches",
            "please check my math for the average",
            "serial parity help",
            "How to find which line break.",
            "How do I make a case for this board",
            "the pico board is for my display case",
            "how do i turn the number to text so it shows",
            "Can I write a big sentence to the serial?",
            "how big can my string be",
            "Can match be used with strings?",
            "I want to print a string and then a variable on the same line",
            "need to order my code",
            "how name the function",
            "How do I say that the functions are for everyone to see",
            "can i see inside the array",
            "how to make numbers smaller",
            "How do I generate random floating point numbers?",
            "single character size",
            "pico or esp32 for stars",
            "pede ba gamitin yung if sa loob ng let?",
            "serial monitor has text",
            "the serial monitor is just empty text",
            "should i see a negative value here",
            "Max ESP-NOW range",
        ] {
            if let Some(told) = answer(question) {
                taken.push(format!("{question}: {}", told.title));
            }
        }
        assert!(taken.is_empty(), "\n{}", taken.join("\n"));
    }

    #[test]
    fn every_piece_is_a_whole_one() {
        let mut names = BTreeSet::new();
        for piece in table() {
            assert!(names.insert(&piece.name), "{} is there twice", piece.name);
            let filled = Filled::of(piece);
            assert!(matches!(piece.single.as_str(), "" | "first" | "of" | "always"), "{}", piece.name);
            let lines = filled.put_into(&piece.lines);
            assert!(syn::parse_file(&format!("fn main() {{\n{lines}\n}}")).is_ok(), "{}: it is no Rust\n{lines}", piece.name);
            assert!(!["{a}", "{b}", "{n}", "{list}"].iter().any(|place| lines.contains(place)), "{}", piece.name);
            assert!(filled.put_into(&piece.title).len() <= 60, "{}: the title is too long", piece.name);
            assert!((40..=330).contains(&piece.told.len()) && piece.told.ends_with('.'), "{}: {} letters", piece.name, piece.told.len());
            assert!(crate::lessons::find(&piece.lesson).is_some(), "{}: no lesson {}", piece.name, piece.lesson);
            assert!(!piece.see.is_empty() && piece.see.iter().all(|id| answers::find(id).is_some()), "{}: a note that is not there", piece.name);
            assert!(!piece.shows.trim().is_empty(), "{} prints nothing", piece.name);
            let has_a_number = piece.takes == Takes::Nothing || piece.takes == Takes::Many || piece.first + piece.last > 0;
            assert!(has_a_number, "{}: no number stands in for the one of the wish", piece.name);
        }
    }
}
