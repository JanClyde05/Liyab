//! A file beside the sketch that is not where the line looks for it, or is not what the line takes it
//! for.
//!
//! The compiler says where it looked as it sees it, from the folder it builds in: "couldn't read
//! `src\../data/home.html`". A student knows the tabs over the sketch, and a folder in the Explorer
//! that is called after the sketch.

use super::*;
use crate::data::{self, Kind, Taken};
use crate::suggest;

/// What is wrong with a file the sketch takes in, or with the line that does it.
pub(super) fn found(slip: &Slip) -> Option<Found> {
    if let Some(found) = without_marks(slip).or_else(|| brought_in_as_in_c(slip)) {
        return Some(found);
    }
    let on_this_line = data::places_in(slip.sheet.known.text())
        .into_iter()
        .find(|taken| taken.line == slip.line);
    let Some(taken) = on_this_line else {
        // Taken in with a macro nobody here knows, or over several lines.
        let is_missing = slip.begins("couldn't read");
        return is_missing.then(|| say(words::FILE_NOT_THERE, Mend::Drop)).flatten();
    };
    let stands_there = slip.column == taken.from;
    if slip.begins("couldn't read") {
        return not_there(slip, &taken);
    }
    if slip.has("wasn't a utf-8 file") {
        return as_bytes(slip, &taken, words::FILE_NO_TEXT);
    }
    if slip.begins("unknown character escape") && taken.path.contains('\\') {
        return with_slashes(slip, &taken);
    }
    let kind = if taken.with == "include_bytes" { "&[u8]" } else { "&str" };
    if slip.begins("missing type for") {
        // The place is right behind the name.
        let mend = own(vec![slip.at_mark(format!(": {kind}"))], "A constant says its type.");
        return say_with_line(slip, words::FILE_AS_A_CONSTANT, mend);
    }
    if slip.begins("expected item, found keyword `let`") {
        return say_with_line(slip, words::FILE_AS_A_CONSTANT, own_if(as_a_constant(slip, kind), "A constant is there for the whole sketch."));
    }
    match slip.code {
        "E0308" if stands_there && taken.with == "include_bytes" && slip.label.contains("expected `&str`") => {
            if Kind::of(&taken.path).is_text() {
                let word = over_the_word(slip, &taken, "include_str");
                say_with_line(slip, words::FILE_AS_TEXT, own(vec![word], "The same file, taken in as a text."))
            } else {
                as_bytes(slip, &taken, words::FILE_AS_TEXT)
            }
        }
        "E0308" if stands_there && taken.with == "include_str" && slip.label.contains("u8]") => {
            if Kind::of(&taken.path).is_text() {
                let mend = own_if(over_the_type(slip, &taken, "&str"), "A text says `&str` as its type.");
                say_with_line(slip, words::FILE_AS_BYTES, mend)
            } else {
                as_bytes(slip, &taken, words::FILE_AS_BYTES)
            }
        }
        "E0412" | "E0425" if slip.name(0) == "String" => {
            let mend = own_if(over_the_type(slip, &taken, "&str"), "The text lies in the program, and is lent.");
            say_with_line(slip, words::FILE_IS_LENT, mend)
        }
        _ => None,
    }
}

/// `../data/home.html`, and no such file in the folder.
fn not_there(slip: &Slip, taken: &Taken) -> Option<Found> {
    let files = slip.sheet.known.files();
    let path = taken.path.replace("\\\\", "/").replace('\\', "/");
    let asked = in_the_folder(&path);
    let same = |one: &str, other: &str| one.eq_ignore_ascii_case(other);
    let is_there = files
        .iter()
        .find(|file| same(file, asked))
        .or_else(|| files.iter().find(|file| same(data::last_of(file), data::last_of(asked))));
    if let Some(file) = is_there {
        let mend = own(vec![over_the_path(slip, taken, file)], "The path to the file beside the sketch.");
        return say_with_line(slip, words::FILE_BY_ITS_PATH, mend);
    }
    if slip.advises("a file with the same name in a different directory") {
        return say_with_line(slip, words::FILE_BY_ITS_PATH, Mend::Keep);
    }
    if let Some(file) = nearly(files, asked) {
        let help = Help {
            title: short_or(format!("The file is called `{file}`"), "The file has another name"),
            ..words::FILE_HAS_ANOTHER_NAME
        };
        let mend = own(vec![over_the_path(slip, taken, file)], "The name the file has.");
        return say_with_line(slip, help, mend);
    }
    let help = if files.is_empty() { words::NO_FILES_YET } else { words::FILE_NOT_THERE };
    let title = short_or(format!("There is no `{asked}` beside the sketch"), help.title);
    say(Help { title, ..help }, Mend::Drop)
}

/// A title with a name in it, or another where the name is long.
fn short_or(title: String, other: &'static str) -> &'static str {
    const LONGEST: usize = 60;
    if title.chars().count() <= LONGEST && title.matches('`').count() == 2 {
        kept(title)
    } else {
        other
    }
}

/// The name of a file in the folder, for a path as somebody writes it who knows the folder from the
/// Explorer: `page-data/index.html`, `./data/index.html`, `/index.html`.
fn in_the_folder(path: &str) -> &str {
    let path = path.trim_start_matches(['.', '/']);
    match path.split_once('/') {
        Some((folder, rest)) if folder.eq_ignore_ascii_case(data::IN_THE_PROJECT) || folder.ends_with("-data") => rest,
        _ => path,
    }
}

/// The one file whose name is nearly this: `index.html` for `index.htm`, `table.csv` for
/// `table.txt`, `style.css` for `styel.css`.
fn nearly<'a>(files: &'a [String], asked: &str) -> Option<&'a str> {
    let stem = |name: &str| name.rsplit_once('.').map_or(name, |(stem, _)| stem).to_ascii_lowercase();
    let wanted = asked.to_ascii_lowercase();
    let is_near = |file: &&String| {
        let name = file.to_ascii_lowercase();
        stem(&name) == stem(&wanted) || (wanted.len() >= 6 && suggest::slips(&name, &wanted) <= 2)
    };
    let mut near = files.iter().filter(is_near);
    let first = near.next()?;
    near.next().is_none().then_some(first.as_str())
}

fn over_the_path(slip: &Slip, taken: &Taken, file: &str) -> Change {
    let path = format!("../{}/{file}", data::IN_THE_PROJECT);
    slip.sheet.change(taken.line, taken.path_from, taken.path_to, path)
}

fn over_the_word(slip: &Slip, taken: &Taken, word: &str) -> Change {
    let ends = taken.from + taken.with.len();
    slip.sheet.change(taken.line, taken.from, ends, word)
}

/// The type between the name and the sign `=`, written anew. Nothing where the line has none, or has
/// it already.
fn over_the_type(slip: &Slip, taken: &Taken, kind: &str) -> Option<Change> {
    let line = slip.sheet.line(taken.line);
    let before = cut(line, 1, taken.from);
    let colon = before.find(':')?;
    let equals = before.rfind('=')?;
    let written = before.get(colon + 1..equals)?;
    if written.contains([',', '(', '|']) || written.trim() == kind {
        return None;
    }
    let column = |byte: usize| before[..byte].chars().count() + 1;
    let gap = written.len() - written.trim_start().len();
    let from = column(colon + 1 + gap);
    let to = from + written.trim().chars().count();
    Some(slip.sheet.change(taken.line, from, to, kind))
}

/// `let page = include_str!("../data/index.html");` outside every function, as the constant it has
/// to be there.
fn as_a_constant(slip: &Slip, kind: &str) -> Option<Change> {
    let line = slip.sheet.line(slip.line);
    let behind = line.trim_start().strip_prefix("let ")?.trim_start();
    let behind = behind.strip_prefix("mut ").unwrap_or(behind).trim_start();
    let (name, value) = behind.split_once('=')?;
    let name = name.split(':').next()?.trim();
    let gap = &line[..line.len() - line.trim_start().len()];
    sketch::is_a_name(name).then(|| slip.sheet.line_anew(slip.line, &format!("{gap}const {name}: {kind} = {}", value.trim())))
}

/// The file taken in as its bytes: another word, and another type before it.
fn as_bytes(slip: &Slip, taken: &Taken, help: Help) -> Option<Found> {
    let mut changes: Vec<Change> = over_the_type(slip, taken, "&[u8]").into_iter().collect();
    if taken.with != "include_bytes" {
        changes.push(over_the_word(slip, taken, "include_bytes"));
    }
    say_with_line(slip, help, own(changes, "The file as its bytes, one number after the other."))
}

/// `"..\data\index.html"`
fn with_slashes(slip: &Slip, taken: &Taken) -> Option<Found> {
    let path = taken.path.replace("\\\\", "/").replace('\\', "/");
    let file = in_the_folder(&path);
    let is_known = slip.sheet.known.files().iter().any(|known| known == file);
    let is_right = is_known || data::name_in(&path).is_some();
    let mend = own_if(is_right.then(|| over_the_path(slip, taken, file)), "The same path, with the other sign.");
    say_with_line(slip, words::PATH_WITH_SLASHES, mend)
}

/// `include_str!(../data/index.html)`
fn without_marks(slip: &Slip) -> Option<Found> {
    let is_about_it = slip.has("argument must be a string literal")
        || slip.has("include_str! takes 1 argument")
        || slip.has("include_bytes! takes 1 argument");
    if !is_about_it {
        return None;
    }
    let line = slip.sheet.line(slip.line);
    let begins = ["include_str!(", "include_bytes!("]
        .into_iter()
        .find_map(|word| line.find(word).map(|at| at + word.len()))?;
    let inside = &line[begins..begins + line[begins..].find(')')?];
    let path = inside.trim().replace('\\', "/");
    let is_a_path = !path.is_empty() && !path.contains(['"', '\'', ',', ' ', '(']) && path.contains('.');
    let change = is_a_path.then(|| {
        let from = line[..begins].chars().count() + 1;
        let to = from + inside.chars().count();
        let file = in_the_folder(&path);
        let is_known = slip.sheet.known.files().iter().any(|known| known == file);
        let path = if is_known { format!("../{}/{file}", data::IN_THE_PROJECT) } else { path };
        slip.sheet.change(slip.line, from, to, format!("\"{path}\""))
    });
    say_with_line(slip, words::PATH_IN_MARKS, own_if(change, "The path as a text."))
}

/// `#include "../data/index.html"`: C pastes a file into the program, whatever is in it.
fn brought_in_as_in_c(slip: &Slip) -> Option<Found> {
    let line = slip.sheet.line(slip.line).trim();
    let path = line.strip_prefix('#')?.trim_start().strip_prefix("include")?.trim();
    let path = path.strip_prefix('"')?.strip_suffix('"')?.replace('\\', "/");
    let file = in_the_folder(&path);
    let is_a_file = matches!(
        Kind::of(file),
        Kind::Page | Kind::Style | Kind::Script | Kind::Json | Kind::Table | Kind::Picture
    ) || file.to_ascii_lowercase().ends_with(".txt");
    if !is_a_file {
        return None;
    }
    let mend = own(
        vec![slip.sheet.line_anew(slip.line, &data::line_for(file))],
        "The file has a name in the program then.",
    );
    say_with_line(slip, words::FILE_WITH_A_NAME, mend)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files() -> Vec<String> {
        ["index.html", "table.csv", "img/logo.png", "app.js"].map(str::to_string).to_vec()
    }

    #[test]
    fn a_path_is_read_as_the_name_of_a_file_in_the_folder() {
        for (path, name) in [
            ("../data/index.html", "index.html"),
            ("data/index.html", "index.html"),
            ("/data/index.html", "index.html"),
            ("./index.html", "index.html"),
            ("../page-data/img/logo.png", "img/logo.png"),
            ("img/logo.png", "img/logo.png"),
        ] {
            assert_eq!(in_the_folder(path), name, "{path}");
        }
    }

    #[test]
    fn a_file_whose_name_is_nearly_right_is_found_when_it_is_the_only_one() {
        let files = files();
        assert_eq!(nearly(&files, "index.htm"), Some("index.html"));
        assert_eq!(nearly(&files, "table.txt"), Some("table.csv"));
        assert_eq!(nearly(&files, "idnex.html"), Some("index.html"));
        assert_eq!(nearly(&files, "home.html"), None);
        assert_eq!(nearly(&files, "app.css"), Some("app.js"));
        assert_eq!(nearly(&["a1.txt".to_string(), "a2.txt".to_string()], "a3.txt.old"), None);
        assert_eq!(nearly(&[], "index.html"), None);
    }
}
