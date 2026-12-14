//! The places in a sketch where a student's own words still have to go.
//!
//! A program that joins a network needs the name of that network and its password, and
//! Liyab cannot know them. So every example that joins one holds a placeholder in each
//! of the two places, in capitals, and says beside it what goes there. A sketch that
//! still holds one builds, because nothing is wrong with its Rust. It is not sent to a
//! board, because it could never join: the student is told which lines to fill in first.
//!
//! The owner asked for exactly this on 14 December 2026: a placeholder, and the user
//! told to put the real SSID and PASSWORD there.

/// What stands where the name of the student's network goes.
pub const WIFI_NAME: &str = "YOUR_WIFI_NAME";
/// What stands where the password of that network goes.
pub const WIFI_PASSWORD: &str = "YOUR_WIFI_PASSWORD";

/// What a placeholder stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    /// The name of a network, which is its SSID.
    Name,
    /// The password of that network.
    Password,
}

/// Every text that is a placeholder, and what it stands for. The last two are what the
/// examples said before build 11: a sketch that was saved from one of them still holds
/// them, and could join a network no more than the new ones can.
const KNOWN: &[(&str, Stands)] = &[
    (WIFI_NAME, Stands::Name),
    (WIFI_PASSWORD, Stands::Password),
    ("the name of your network", Stands::Name),
    ("its password", Stands::Password),
];

/// A placeholder that is still in a sketch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placeholder {
    /// The line it is on, counted from one.
    pub line: usize,
    /// The placeholder as it is written there, without its quotes.
    pub text: &'static str,
    pub stands: Stands,
}

/// What is between quotes on one line of a program, outside its comments.
fn quoted(line: &str) -> Vec<&str> {
    let bytes = line.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'/' if bytes.get(at + 1) == Some(&b'/') => break,
            // A quote that is a character by itself, '"', opens nothing.
            b'\'' if bytes.get(at + 1) == Some(&b'"') && bytes.get(at + 2) == Some(&b'\'') => at += 3,
            b'"' => {
                let from = at + 1;
                let mut end = from;
                while end < bytes.len() && bytes[end] != b'"' {
                    // What follows a backslash belongs to the text, a quote too.
                    end += if bytes[end] == b'\\' { 2 } else { 1 };
                }
                let end = end.min(bytes.len());
                if let Some(text) = line.get(from..end) {
                    found.push(text);
                }
                at = end + 1;
            }
            _ => at += 1,
        }
    }
    found
}

/// The placeholders that are still in a sketch, in the order they stand in it.
pub fn find(source: &str) -> Vec<Placeholder> {
    let mut found = Vec::new();
    for (index, line) in source.lines().enumerate() {
        for text in quoted(line) {
            if let Some((known, stands)) = KNOWN.iter().find(|(known, _)| *known == text) {
                found.push(Placeholder {
                    line: index + 1,
                    text: known,
                    stands: *stands,
                });
            }
        }
    }
    found
}

/// The lines of some placeholders in words: "line 23", "lines 23 and 24", "lines 5, 9 and
/// 12". A line with two of them is said once.
pub fn lines(found: &[Placeholder]) -> String {
    let mut numbers: Vec<usize> = found.iter().map(|placeholder| placeholder.line).collect();
    numbers.dedup();
    match numbers.as_slice() {
        [] => String::new(),
        [one] => format!("line {one}"),
        [first @ .., last] => {
            let first: Vec<String> = first.iter().map(|number| number.to_string()).collect();
            format!("lines {} and {last}", first.join(", "))
        }
    }
}

/// What is said when an upload is asked for and the sketch still holds a placeholder.
/// It begins with what happened and why, names each line and what it still says, and
/// ends with what to do. `explain::of_text` knows it by the end of its first sentence.
pub fn refusal(found: &[Placeholder]) -> String {
    let each: Vec<String> = found
        .iter()
        .map(|placeholder| format!("line {} still says {}", placeholder.line, placeholder.text))
        .collect();
    let each = match each.as_slice() {
        [] => return String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    };
    let mut each = each;
    // The sentence begins with a capital.
    each.replace_range(..1, "L");
    let names = found.iter().any(|placeholder| placeholder.stands == Stands::Name);
    let passwords = found.iter().any(|placeholder| placeholder.stands == Stands::Password);
    let real = match (names, passwords) {
        (true, true) => "the real name of your network, which is its SSID, and its real password",
        (true, false) => "the real name of your network, which is its SSID,",
        _ => "the real password of your network",
    };
    format!(
        "Nothing was sent to the board, because this sketch still holds a placeholder. {each}. Put {real} between the quotes, then press Upload again."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const JOINS: &str = "#![no_std]\n// \"YOUR_WIFI_NAME\" in a comment is no placeholder.\nconst SSID: &str = \"YOUR_WIFI_NAME\"; // the name\nconst PASSWORD: &str = \"YOUR_WIFI_PASSWORD\";\nfn main() {}\n";

    #[test]
    fn the_placeholders_of_a_sketch_are_found_with_their_lines() {
        let found = find(JOINS);
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!((found[0].line, found[0].text, found[0].stands), (3, WIFI_NAME, Stands::Name));
        assert_eq!((found[1].line, found[1].text, found[1].stands), (4, WIFI_PASSWORD, Stands::Password));
        assert_eq!(lines(&found), "lines 3 and 4");
        assert_eq!(lines(&found[..1]), "line 3");
        assert_eq!(lines(&[]), "");
    }

    #[test]
    fn a_sketch_with_real_words_in_it_has_none() {
        let filled = JOINS
            .replace("= \"YOUR_WIFI_NAME\"", "= \"Bahay ni Lola\"")
            .replace(WIFI_PASSWORD, "kape-at-pandesal");
        // The comment on line 2 still names the placeholder, and that does not count.
        assert!(filled.contains(WIFI_NAME));
        assert!(find(&filled).is_empty());
        // A longer text that only contains one is somebody's own text.
        assert!(find("let a = \"YOUR_WIFI_NAME_2\";").is_empty());
        // Neither does a word of the program that is not between quotes.
        assert!(find("let YOUR_WIFI_NAME = 3;").is_empty());
        // A quote inside a text, and a quote that is a character, open nothing new.
        assert!(find("print!(\"say \\\"YOUR_WIFI_NAME\\\" aloud\");").is_empty());
        assert_eq!(find("let quote = '\"'; join(\"YOUR_WIFI_NAME\");").len(), 1);
    }

    #[test]
    fn what_the_examples_said_before_is_a_placeholder_too() {
        let old = "const SSID: &str = \"the name of your network\";\nconst PASSWORD: &str = \"its password\";\n";
        let found = find(old);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].stands, Stands::Name);
        assert_eq!(found[1].stands, Stands::Password);
    }

    #[test]
    fn the_refusal_says_what_happened_which_lines_and_what_to_do() {
        let words = refusal(&find(JOINS));
        assert_eq!(
            words,
            "Nothing was sent to the board, because this sketch still holds a placeholder. Line 3 still says YOUR_WIFI_NAME and line 4 still says YOUR_WIFI_PASSWORD. Put the real name of your network, which is its SSID, and its real password between the quotes, then press Upload again."
        );
        // Two on one line, as the libraries write them, are both named, and the line once.
        let one_line = find("let wifi = Wifi::join(\"YOUR_WIFI_NAME\", \"YOUR_WIFI_PASSWORD\");");
        assert_eq!(one_line.len(), 2);
        assert_eq!(lines(&one_line), "line 1");
        assert!(refusal(&one_line).contains("Line 1 still says YOUR_WIFI_NAME and line 1 still says YOUR_WIFI_PASSWORD."));
        // Only the password left: only the password is asked for.
        let password = find("join(\"Bahay\", \"YOUR_WIFI_PASSWORD\");");
        assert!(refusal(&password).contains("Put the real password of your network between the quotes"));
        assert_eq!(refusal(&[]), "");
        // Plain help is found for it by its words.
        let help = crate::explain::of_text(&words).expect("the refusal has plain words");
        assert!(help.title.contains("network"), "{}", help.title);
    }
}
