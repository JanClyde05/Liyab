//! The other files of a sketch, and the folder they lie in.
//!
//! A sketch is one file of Rust. A web page, a style sheet or a table of numbers is none, and
//! reads badly inside it. So a sketch can have a folder for them beside it: `light.rs` has
//! `light-data`. When the sketch is built, the folder is copied into its project as `data`,
//! beside `src`, and the sketch takes a file in with a line of plain Rust:
//!
//! ```text
//! const INDEX_HTML: &str = include_str!("../data/index.html");
//! ```
//!
//! The file is a part of the program then, and goes to the chip with it. A sketch of Arduino for
//! an ESP32 has a `data` folder too. There it is a second thing to upload, with a tool of its
//! own, into a small file system on the chip, and a program that finds that file system empty
//! shows nothing. Here nothing can be forgotten: a file that is missing is said by the compiler,
//! before the board is touched.

use crate::paths;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// What follows the name of a sketch in the name of its folder.
const ENDS: &str = "-data";

/// The folder in the project that is built, beside `src`.
pub const IN_THE_PROJECT: &str = "data";

/// The most that is taken along, all files together, in bytes. It is more than the memory of
/// most boards. It is there so that a folder of films put here by mistake is not copied at
/// every build.
pub const MOST: u64 = 8 * 1024 * 1024;

/// How many files are taken along, and how deep folders may lie in the folder.
const MOST_FILES: usize = 200;
const DEEPEST: usize = 4;

/// The longest file that is opened to be written in, in bytes.
pub const LONGEST_TEXT: u64 = 512 * 1024;

/// What a file is, by the end of its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Page,
    Style,
    Script,
    Json,
    Table,
    Text,
    Picture,
    Other,
}

impl Kind {
    /// The kinds a person can begin a file as, in the order they are offered.
    pub const TO_BEGIN: [Kind; 6] = [Kind::Page, Kind::Style, Kind::Script, Kind::Text, Kind::Table, Kind::Json];

    pub fn of(name: &str) -> Kind {
        let ending = name.rsplit_once('.').map_or("", |(_, ending)| ending).to_ascii_lowercase();
        match ending.as_str() {
            "html" | "htm" => Kind::Page,
            "css" => Kind::Style,
            "js" | "mjs" => Kind::Script,
            "json" => Kind::Json,
            "csv" | "tsv" => Kind::Table,
            "txt" | "md" | "xml" | "svg" | "toml" | "ini" | "pem" | "rs" => Kind::Text,
            "png" | "jpg" | "jpeg" | "gif" | "bmp" | "ico" | "webp" => Kind::Picture,
            _ => Kind::Other,
        }
    }

    /// What it is called where it is chosen.
    pub fn title(self) -> &'static str {
        match self {
            Kind::Page => "Web page",
            Kind::Style => "Style",
            Kind::Script => "Script",
            Kind::Json => "JSON",
            Kind::Table => "Table",
            Kind::Text => "Text",
            Kind::Picture => "Picture",
            Kind::Other => "File",
        }
    }

    /// What it is for, in a sentence.
    pub fn about(self) -> &'static str {
        match self {
            Kind::Page => "What a browser shows. HTML says what is on the page: a heading, a button, a line of text.",
            Kind::Style => "How a page looks: colors, sizes, the space between things. It is written in CSS.",
            Kind::Script => "What a page does by itself: ask the board for a number, show it, send a click. It is JavaScript.",
            Kind::Json => "Values with their names, the way programs send them to each other.",
            Kind::Table => "Numbers in rows, with a comma between them. Any spreadsheet can write one.",
            Kind::Text => "Plain words, for a message, a certificate or a list.",
            Kind::Picture => "A picture. The sketch takes it in as its bytes.",
            Kind::Other => "Any other file. The sketch takes it in as its bytes.",
        }
    }

    /// The end of the name of a new file of this kind.
    pub fn ending(self) -> &'static str {
        match self {
            Kind::Page => "html",
            Kind::Style => "css",
            Kind::Script => "js",
            Kind::Json => "json",
            Kind::Table => "csv",
            Kind::Text | Kind::Picture | Kind::Other => "txt",
        }
    }

    /// The name that is offered for a new file of this kind.
    pub fn first_name(self) -> &'static str {
        match self {
            Kind::Page => "index.html",
            Kind::Style => "style.css",
            Kind::Script => "app.js",
            Kind::Json => "settings.json",
            Kind::Table => "table.csv",
            Kind::Text | Kind::Picture | Kind::Other => "notes.txt",
        }
    }

    /// Whether it holds letters, and is taken in as a text.
    pub fn is_text(self) -> bool {
        !matches!(self, Kind::Picture | Kind::Other)
    }

    /// What a new file begins as: small, right, and with a word where the person goes on.
    pub fn begins_as(self) -> &'static str {
        match self {
            Kind::Page => PAGE,
            Kind::Style => STYLE,
            Kind::Script => SCRIPT,
            Kind::Json => "{\n    \"name\": \"my board\",\n    \"every_ms\": 500\n}\n",
            Kind::Table => "degrees,percent\n20,45\n25,50\n",
            Kind::Text | Kind::Picture | Kind::Other => "",
        }
    }
}

const PAGE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>My board</title>
</head>
<body>
    <h1>Hello from my board</h1>
    <p>This page lives in the chip.</p>
</body>
</html>
"#;

const STYLE: &str = "body {\n    font-family: sans-serif;\n    margin: 2em;\n}\n\nh1 {\n    color: #c2410c;\n}\n";

const SCRIPT: &str = "// This runs in the browser, not on the board.\nconsole.log(\"the page is open\");\n";

/// One file of the folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataFile {
    /// Its name as the sketch writes it: with `/` between a folder in the folder and a file.
    pub name: String,
    pub kind: Kind,
    pub bytes: u64,
}

/// Where the files of a program come from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Files {
    /// It has none.
    #[default]
    None,
    /// They lie in this folder, which may not be there.
    In(PathBuf),
    /// An example or a lesson brought them: the name of each and what it holds.
    With(Vec<(String, String)>),
}

/// The folder for the files of a sketch: `light-data` beside `light.rs`.
pub fn folder_of(sketch: &Path) -> PathBuf {
    let stem = sketch.file_stem().unwrap_or_default().to_string_lossy();
    sketch.with_file_name(format!("{stem}{ENDS}"))
}

/// Files that Windows and other programs leave in every folder, and that nobody put there.
fn is_left_by_others(name: &str) -> bool {
    name.starts_with('.')
        || name.starts_with("~$")
        || ["thumbs.db", "desktop.ini"].contains(&name.to_ascii_lowercase().as_str())
}

/// Every file in a folder, by its name. A folder that is not there holds none.
pub fn list(folder: &Path) -> Vec<DataFile> {
    let mut found = Vec::new();
    look_through(folder, "", 0, &mut found);
    found.sort_by_key(|file| (file.name.matches('/').count(), file.name.to_lowercase()));
    found
}

fn look_through(folder: &Path, before: &str, deep: usize, found: &mut Vec<DataFile>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if is_left_by_others(&name) || found.len() > MOST_FILES {
            continue;
        }
        let Ok(about) = entry.metadata() else {
            continue;
        };
        let whole = format!("{before}{name}");
        if about.is_dir() {
            if deep < DEEPEST {
                look_through(&entry.path(), &format!("{whole}/"), deep + 1, found);
            }
        } else {
            found.push(DataFile {
                kind: Kind::of(&name),
                name: whole,
                bytes: about.len(),
            });
        }
    }
}

/// The path of a file of the folder.
pub fn path_of(folder: &Path, name: &str) -> PathBuf {
    name.split('/').fold(folder.to_path_buf(), |path, part| path.join(part))
}

/// Why a file cannot have this name, or nothing when it can.
pub fn why_not_named(name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some("A file has a name of at least one letter.".to_string());
    }
    if let Some(wrong) = name.chars().find(|letter| "\\/:*?\"<>|".contains(*letter) || letter.is_control()) {
        return Some(format!("Windows allows no `{wrong}` in the name of a file."));
    }
    if name.ends_with('.') {
        return Some("The name of a file cannot end in a dot.".to_string());
    }
    if name.starts_with('.') || is_left_by_others(name) {
        return Some("A file with this name is left out when the sketch is built. Give it another.".to_string());
    }
    if paths::kept_by_windows(name) {
        return Some("Windows keeps this name for itself.".to_string());
    }
    if name.len() > 60 {
        return Some("That is a long name for a file. Sixty letters are the most.".to_string());
    }
    None
}

/// The name with the end its kind has, where it was typed without one.
pub fn with_its_ending(name: &str, kind: Kind) -> String {
    let name = name.trim();
    match name.rsplit_once('.') {
        Some((stem, ending)) if !stem.is_empty() && !ending.is_empty() => name.to_string(),
        _ => format!("{}.{}", name.trim_end_matches('.'), kind.ending()),
    }
}

/// Makes a file in the folder, and the folder where there is none yet. A file that is there is
/// never written over.
pub fn create(folder: &Path, name: &str, holds: &str) -> Result<PathBuf, String> {
    if let Some(why) = why_not_named(name) {
        return Err(why);
    }
    let name = name.trim();
    let is_there = list(folder).iter().any(|file| file.name.eq_ignore_ascii_case(name));
    let path = path_of(folder, name);
    if is_there || path.exists() {
        return Err(format!("There is a {name} in the data folder already."));
    }
    std::fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    std::fs::write(&path, holds).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(path)
}

/// The name of a file without the folders it lies in: `logo.png` for `img/logo.png`.
pub fn last_of(name: &str) -> &str {
    name.rsplit_once('/').map_or(name, |(_, last)| last)
}

/// A new name for a file, in the folder it lies in: `img/crab.png` for `img/logo.png` and
/// `crab.png`.
pub fn beside(old: &str, new: &str) -> String {
    match old.rsplit_once('/') {
        Some((folder, _)) => format!("{folder}/{}", new.trim()),
        None => new.trim().to_string(),
    }
}

/// Gives a file another name. It stays in the folder it lies in. What it is called then, with
/// that folder.
pub fn rename(folder: &Path, old: &str, new: &str) -> Result<String, String> {
    if let Some(why) = why_not_named(new) {
        return Err(why);
    }
    let new = beside(old, new);
    let is_the_same = old.eq_ignore_ascii_case(&new);
    let is_there = list(folder).iter().any(|file| file.name.eq_ignore_ascii_case(&new));
    if is_there && !is_the_same {
        return Err(format!("There is a {new} in the data folder already."));
    }
    let (from, to) = (path_of(folder, old), path_of(folder, &new));
    std::fs::rename(&from, &to).map_err(|error| format!("{}: {error}", from.display()))?;
    Ok(new)
}

/// The text of a file, for the editor. An error says why it cannot be written in here.
pub fn text_of(path: &Path) -> Result<String, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let about = std::fs::metadata(path).map_err(|_| format!("{name} is not there any more."))?;
    if about.len() > LONGEST_TEXT {
        return Err(format!("{name} is long: {} KB. Liyab opens files of up to {} KB.", about.len() / 1024, LONGEST_TEXT / 1024));
    }
    let bytes = std::fs::read(path).map_err(|error| format!("{name}: {error}"))?;
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").map_or(bytes.clone(), <[u8]>::to_vec);
    String::from_utf8(bytes).map_err(|_| format!("{name} holds no text, so there is nothing to write in it here."))
}

/// The name a file has in the sketch: `INDEX_HTML` for `index.html`.
pub fn constant_of(name: &str) -> String {
    let mut constant = String::new();
    for letter in name.chars() {
        if letter.is_ascii_alphanumeric() {
            constant.push(letter.to_ascii_uppercase());
        } else if !constant.is_empty() && !constant.ends_with('_') {
            constant.push('_');
        }
    }
    let constant = constant.trim_end_matches('_').to_string();
    match constant.chars().next() {
        None => "FILE".to_string(),
        Some(first) if first.is_ascii_digit() => format!("FILE_{constant}"),
        Some(_) => constant,
    }
}

/// The line that takes a file into the sketch.
pub fn line_for(name: &str) -> String {
    let constant = constant_of(name);
    if Kind::of(name).is_text() {
        format!("const {constant}: &str = include_str!(\"../{IN_THE_PROJECT}/{name}\");")
    } else {
        format!("const {constant}: &[u8] = include_bytes!(\"../{IN_THE_PROJECT}/{name}\");")
    }
}

/// A place in a sketch that takes a file in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    /// The word it is taken in with: `include_str` or `include_bytes`.
    pub with: &'static str,
    /// The path as it is written there.
    pub path: String,
    /// The line it stands in, counted from one.
    pub line: usize,
    /// The columns, counted from one: from the first letter of the word to behind its last
    /// bracket.
    pub from: usize,
    pub to: usize,
    /// The columns of the path, without its quotation marks.
    pub path_from: usize,
    pub path_to: usize,
}

/// Every place in a sketch that takes a file in. A line that is a remark takes none.
pub fn places_in(sketch: &str) -> Vec<Taken> {
    let mut found = Vec::new();
    for (at, line) in sketch.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        for (with, begins) in [("include_str", "include_str!("), ("include_bytes", "include_bytes!(")] {
            for (place, _) in line.match_indices(begins) {
                let behind = &line[place + begins.len()..];
                let gap = behind.len() - behind.trim_start().len();
                let Some((path, rest)) = behind[gap..].strip_prefix('"').and_then(|inside| inside.split_once('"')) else {
                    continue;
                };
                let column = |byte: usize| line[..byte].chars().count() + 1;
                let begins_at = place + begins.len() + gap + 1;
                let ends_at = begins_at + path.len();
                let closes = rest.find(')').map_or(line.len(), |bracket| ends_at + 1 + bracket + 1);
                found.push(Taken {
                    with,
                    path: path.to_string(),
                    line: at + 1,
                    from: column(place),
                    to: column(closes),
                    path_from: column(begins_at),
                    path_to: column(ends_at),
                });
            }
        }
    }
    found.sort_by_key(|taken| (taken.line, taken.from));
    found
}

/// The name of a file in the data folder, for a path as a sketch has to write it. Nothing for a
/// path to somewhere else.
pub fn name_in(path: &str) -> Option<&str> {
    path.strip_prefix("../")?.strip_prefix(IN_THE_PROJECT)?.strip_prefix('/')
}

/// The files of the data folder a sketch takes in, with the line each is named in, counted from
/// one.
pub fn taken_in(sketch: &str) -> Vec<(String, usize)> {
    places_in(sketch)
        .into_iter()
        .filter_map(|taken| name_in(&taken.path).map(|name| (name.to_string(), taken.line)))
        .collect()
}

/// The sketch with a file under its new name, and the lines where the old one stood, counted from
/// one. Nothing when no line takes the file in. The name of the constant stays: the rest of the
/// sketch says it.
pub fn named_anew(sketch: &str, old: &str, new: &str) -> Option<(String, Vec<usize>)> {
    let numbers: Vec<usize> = taken_in(sketch)
        .into_iter()
        .filter(|(name, _)| name == old)
        .map(|(_, line)| line)
        .collect();
    if numbers.is_empty() {
        return None;
    }
    let was = format!("\"../{IN_THE_PROJECT}/{old}\"");
    let is = format!("\"../{IN_THE_PROJECT}/{new}\"");
    let anew = sketch
        .split_inclusive('\n')
        .enumerate()
        .map(|(at, line)| if numbers.contains(&(at + 1)) { line.replace(&was, &is) } else { line.to_string() })
        .collect();
    Some((anew, numbers))
}

/// The sketch with the line that takes a file in, below its last `use`, and the number of that
/// line. Nothing when the sketch has the file already.
pub fn put_into(sketch: &str, name: &str) -> Option<(String, usize)> {
    if taken_in(sketch).iter().any(|(taken, _)| taken == name) {
        return None;
    }
    let end = if sketch.contains("\r\n") { "\r\n" } else { "\n" };
    let lines: Vec<&str> = sketch.split_inclusive('\n').collect();
    let mut below = 0;
    let mut is_in_a_use = false;
    for (at, line) in lines.iter().enumerate() {
        let code = line.trim();
        let begins_a_use = code.starts_with("use ") || code.starts_with("pub use ") || code.starts_with("extern crate ");
        let is_above_all = code.is_empty() || code.starts_with("//") || code.starts_with("#![");
        // A constant of the same kind keeps its kind company.
        let is_another = code.starts_with("const ") && (code.contains("include_str!(") || code.contains("include_bytes!("));
        if begins_a_use || is_in_a_use {
            is_in_a_use = !code.ends_with(';');
            below = at + 1;
        } else if is_another || code.starts_with("#![") || code.starts_with("//!") {
            below = at + 1;
        } else if !is_above_all {
            break;
        }
    }
    let mut anew: String = lines[..below].concat();
    if !anew.is_empty() && !anew.ends_with('\n') {
        anew.push_str(end);
    }
    let follows_another = below > 0 && lines[below - 1].contains("include_");
    if below > 0 && !follows_another {
        anew.push_str(end);
    }
    let number = anew.matches('\n').count() + 1;
    anew.push_str(&line_for(name));
    anew.push_str(end);
    let rest = lines[below..].concat();
    if !rest.is_empty() && !rest.trim_start_matches([' ', '\t']).starts_with(['\n', '\r']) {
        anew.push_str(end);
    }
    anew.push_str(&rest);
    Some((anew, number))
}

/// Copies the files of a program into its project: what changed is written, what is gone goes,
/// and everything else is left as it was, so that the compiler has no more to do than it must.
/// Gives how many bytes there are, all together.
pub fn carry(files: &Files, project: &Path) -> Result<u64, String> {
    let into = project.join(IN_THE_PROJECT);
    let mut wanted: BTreeSet<String> = BTreeSet::new();
    let mut bytes = 0;
    match files {
        Files::None => {}
        Files::In(folder) => {
            let found = list(folder);
            bytes = found.iter().map(|file| file.bytes).sum();
            if bytes > MOST || found.len() > MOST_FILES {
                return Err(format!(
                    "The data folder of this sketch holds {} files with {:.1} MB together. Everything in it goes into the program, and that is more than a chip has room for. Take out what the sketch does not need: {}",
                    found.len(),
                    bytes as f64 / 1_048_576.0,
                    folder.display()
                ));
            }
            for file in found {
                let from = path_of(folder, &file.name);
                let holds = std::fs::read(&from).map_err(|error| format!("{}: {error}", from.display()))?;
                write_if_changed(&path_of(&into, &file.name), &holds)?;
                wanted.insert(file.name);
            }
        }
        Files::With(files) => {
            for (name, holds) in files {
                bytes += holds.len() as u64;
                write_if_changed(&path_of(&into, name), holds.as_bytes())?;
                wanted.insert(name.clone());
            }
        }
    }
    for file in list(&into) {
        if !wanted.contains(&file.name) {
            // One that cannot be taken away now is taken away the next time.
            let _ = std::fs::remove_file(path_of(&into, &file.name));
        }
    }
    Ok(bytes)
}

fn write_if_changed(path: &Path, holds: &[u8]) -> Result<(), String> {
    if std::fs::read(path).is_ok_and(|old| old == holds) {
        return Ok(());
    }
    let say = |error: std::io::Error| format!("Could not write {}: {error}", path.display());
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(say)?;
    }
    std::fs::write(path, holds).map_err(say)
}

/// The name of each file of a program and what it holds.
pub fn read_all(files: &Files) -> Vec<(String, Vec<u8>)> {
    match files {
        Files::None => Vec::new(),
        Files::In(folder) => list(folder)
            .into_iter()
            .filter_map(|file| Some((std::fs::read(path_of(folder, &file.name)).ok()?, file.name)))
            .map(|(holds, name)| (name, holds))
            .collect(),
        Files::With(files) => files
            .iter()
            .map(|(name, holds)| (name.clone(), holds.as_bytes().to_vec()))
            .collect(),
    }
}

/// Gives the files of a program to a sketch: into the folder beside it, where none of the same
/// name is written over. Gives how many were written.
pub fn give(files: &Files, sketch: &Path) -> Result<usize, String> {
    let folder = folder_of(sketch);
    if matches!(files, Files::In(from) if *from == folder) {
        return Ok(0);
    }
    let mut written = 0;
    for (name, holds) in read_all(files) {
        let path = path_of(&folder, &name);
        if !path.exists() {
            write_if_changed(&path, &holds)?;
            written += 1;
        }
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty folder of its own for a test.
    fn a_place(name: &str) -> PathBuf {
        let place = crate::test_folder(name);
        let _ = std::fs::remove_dir_all(&place);
        std::fs::create_dir_all(&place).unwrap();
        place
    }

    fn names(folder: &Path) -> Vec<String> {
        list(folder).into_iter().map(|file| file.name).collect()
    }

    const SKETCH: &str = "//! A page.\n#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\nuse core::{\n    fmt,\n};\n\n#[entry]\nfn main() -> ! {\n    loop {}\n}\n";

    #[test]
    fn the_folder_lies_beside_the_sketch() {
        assert_eq!(folder_of(Path::new("D:\\class\\my light.rs")), PathBuf::from("D:\\class\\my light-data"));
        assert_eq!(folder_of(Path::new("light.v2.rs")), PathBuf::from("light.v2-data"));
    }

    #[test]
    fn a_file_is_made_listed_and_named_anew_and_never_written_over() {
        let folder = a_place("data-made").join("light-data");
        assert_eq!(list(&folder), []);
        create(&folder, "index.html", Kind::Page.begins_as()).unwrap();
        create(&folder, " notes.txt ", "hello").unwrap();
        std::fs::create_dir_all(folder.join("img")).unwrap();
        std::fs::write(folder.join("img").join("logo.png"), [0x89, b'P', b'N', b'G']).unwrap();
        std::fs::write(folder.join("Thumbs.db"), "x").unwrap();
        std::fs::write(folder.join(".hidden"), "x").unwrap();
        assert_eq!(names(&folder), ["index.html", "notes.txt", "img/logo.png"]);
        assert_eq!(list(&folder)[2].kind, Kind::Picture);
        assert!(create(&folder, "INDEX.html", "").unwrap_err().contains("already"));
        assert!(std::fs::read_to_string(folder.join("index.html")).unwrap().contains("<h1>"));
        assert!(rename(&folder, "notes.txt", "index.html").unwrap_err().contains("already"));
        rename(&folder, "notes.txt", "words.txt").unwrap();
        // Only the size of the letters: the file is not in its own way.
        rename(&folder, "words.txt", "Words.txt").unwrap();
        assert_eq!(names(&folder), ["index.html", "Words.txt", "img/logo.png"]);
        assert_eq!(text_of(&folder.join("Words.txt")).unwrap(), "hello");
        assert!(text_of(&folder.join("img").join("logo.png")).unwrap_err().contains("no text"));
        // A file in a folder of its own stays in that folder.
        assert_eq!(last_of("img/logo.png"), "logo.png");
        assert_eq!(rename(&folder, "img/logo.png", "crab.png").unwrap(), "img/crab.png");
        assert_eq!(names(&folder), ["index.html", "Words.txt", "img/crab.png"]);
        assert!(rename(&folder, "img/crab.png", "../crab.png").is_err());
        assert!(text_of(&folder.join("gone.txt")).unwrap_err().contains("not there"));
    }

    #[test]
    fn a_name_that_cannot_be_is_said() {
        for name in ["", "  ", "a/b.html", "what?.txt", "com3.txt", "page.", ".gitignore", "Thumbs.db"] {
            assert!(why_not_named(name).is_some(), "{name}");
        }
        for name in ["index.html", "my page.html", "data", "logo-2.png", "naïve.txt"] {
            assert_eq!(why_not_named(name), None, "{name}");
        }
        assert_eq!(with_its_ending("index", Kind::Page), "index.html");
        assert_eq!(with_its_ending("index.", Kind::Page), "index.html");
        assert_eq!(with_its_ending("page.htm", Kind::Page), "page.htm");
        assert_eq!(with_its_ending(" words ", Kind::Text), "words.txt");
    }

    #[test]
    fn a_file_is_taken_in_with_one_line_below_the_last_use() {
        assert_eq!(
            line_for("index.html"),
            "const INDEX_HTML: &str = include_str!(\"../data/index.html\");"
        );
        assert_eq!(
            line_for("img/logo 2.png"),
            "const IMG_LOGO_2_PNG: &[u8] = include_bytes!(\"../data/img/logo 2.png\");"
        );
        assert_eq!(constant_of("404.html"), "FILE_404_HTML");
        assert_eq!(constant_of("ü"), "FILE");

        let (with_one, line) = put_into(SKETCH, "index.html").unwrap();
        assert_eq!(with_one.lines().nth(line - 1), Some(line_for("index.html").as_str()));
        assert!(with_one.contains("};\n\nconst INDEX_HTML"), "{with_one}");
        assert!(with_one.contains("index.html\");\n\n#[entry]"), "{with_one}");
        assert_eq!(taken_in(&with_one), [("index.html".to_string(), line)]);
        assert_eq!(put_into(&with_one, "index.html"), None);
        // The next one goes right below it.
        let (with_two, second) = put_into(&with_one, "style.css").unwrap();
        assert_eq!(second, line + 1);
        assert_eq!(taken_in(&with_two).len(), 2);
        assert!(syn::parse_file(&with_two).is_ok());
        // Every other line is where it was, and is what it was.
        let kept: Vec<&str> = with_two.lines().filter(|line| !line.contains("include_") && !line.is_empty()).collect();
        let before: Vec<&str> = SKETCH.lines().filter(|line| !line.is_empty()).collect();
        assert_eq!(kept, before);
    }

    #[test]
    fn the_places_where_files_are_taken_in_are_told_by_their_columns() {
        let sketch = "fn f() {\n    let é = (include_str!( \"../data/a.txt\" ), include_bytes!(\"logo.png\"));\n}\n";
        let places = places_in(sketch);
        let line: Vec<char> = sketch.lines().nth(1).unwrap().chars().collect();
        let cut = |from: usize, to: usize| line[from - 1..to - 1].iter().collect::<String>();
        let shown: Vec<_> = places
            .iter()
            .map(|taken| (taken.with, taken.line, cut(taken.from, taken.to), cut(taken.path_from, taken.path_to)))
            .collect();
        assert_eq!(
            shown,
            [
                ("include_str", 2, "include_str!( \"../data/a.txt\" )".to_string(), "../data/a.txt".to_string()),
                ("include_bytes", 2, "include_bytes!(\"logo.png\")".to_string(), "logo.png".to_string()),
            ]
        );
        assert_eq!(name_in(&places[0].path), Some("a.txt"));
        assert_eq!(name_in(&places[1].path), None);
        assert_eq!(taken_in(sketch), [("a.txt".to_string(), 2)]);
    }

    #[test]
    fn a_file_that_is_named_anew_is_named_anew_in_the_sketch() {
        let (with_one, line) = put_into(SKETCH, "index.html").unwrap();
        let (anew, lines) = named_anew(&with_one, "index.html", "home.html").unwrap();
        assert_eq!(lines, [line]);
        // The rest of the sketch says INDEX_HTML, so that name stays.
        assert_eq!(
            anew.lines().nth(line - 1),
            Some("const INDEX_HTML: &str = include_str!(\"../data/home.html\");")
        );
        assert_eq!(taken_in(&anew), [("home.html".to_string(), line)]);
        assert_eq!(anew.lines().count(), with_one.lines().count());
        // A sketch that does not take it in, and one that says it in a remark, stay as they are.
        assert_eq!(named_anew(SKETCH, "index.html", "home.html"), None);
        let remark = "// include_str!(\"../data/a.txt\")\nfn main() {}\n";
        assert_eq!(named_anew(remark, "a.txt", "b.txt"), None);
    }

    #[test]
    fn a_sketch_of_any_shape_takes_a_file_in() {
        let bare = "fn main() {}\n";
        assert_eq!(put_into(bare, "a.txt").unwrap().0, format!("{}\n\n{bare}", line_for("a.txt")));
        assert_eq!(put_into("", "a.txt").unwrap(), (format!("{}\n", line_for("a.txt")), 1));
        // The line ends of Windows stay what they are.
        let windows = SKETCH.replace('\n', "\r\n");
        let (anew, _) = put_into(&windows, "a.txt").unwrap();
        assert_eq!(anew.matches('\n').count(), anew.matches("\r\n").count());
        // A line that is a remark takes nothing in.
        let remark = "// const A: &str = include_str!(\"../data/a.txt\");\nfn main() {}\n";
        assert_eq!(taken_in(remark), []);
        assert!(put_into(remark, "a.txt").is_some());
        // No `use` at all: below the lines that have to stay on top.
        let (anew, line) = put_into("#![no_std]\n#![no_main]\n\nfn main() {}\n", "a.txt").unwrap();
        assert_eq!((anew.lines().next(), line), (Some("#![no_std]"), 4));
    }

    #[test]
    fn the_project_has_what_the_folder_has_and_nothing_else() {
        let place = a_place("data-carried");
        let folder = place.join("light-data");
        let project = place.join("project");
        create(&folder, "index.html", "one").unwrap();
        create(&folder, "old.txt", "gone soon").unwrap();
        assert_eq!(carry(&Files::In(folder.clone()), &project).unwrap(), 12);
        let there = project.join("data").join("index.html");
        let first = std::fs::metadata(&there).unwrap().modified().unwrap();
        std::fs::remove_file(folder.join("old.txt")).unwrap();
        create(&folder, "style.css", "body{}").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        carry(&Files::In(folder.clone()), &project).unwrap();
        assert_eq!(names(&project.join("data")), ["index.html", "style.css"]);
        // What did not change was not written again: the compiler would build for nothing.
        assert_eq!(std::fs::metadata(&there).unwrap().modified().unwrap(), first);
        // An example brings its own, and a sketch without a folder has none.
        carry(&Files::With(vec![("a.txt".to_string(), "x".to_string())]), &project).unwrap();
        assert_eq!(names(&project.join("data")), ["a.txt"]);
        carry(&Files::In(place.join("not-there")), &project).unwrap();
        assert_eq!(names(&project.join("data")), Vec::<String>::new());
    }

    #[test]
    fn a_folder_that_no_chip_has_room_for_is_said_before_it_is_copied() {
        let place = a_place("data-large");
        let folder = place.join("light-data");
        create(&folder, "film.bin", "").unwrap();
        let file = std::fs::File::create(folder.join("film.bin")).unwrap();
        file.set_len(MOST + 1).unwrap();
        drop(file);
        let why = carry(&Files::In(folder), &place.join("project")).unwrap_err();
        assert!(why.contains("8.0 MB") && why.contains("light-data"), "{why}");
        assert!(!place.join("project").join("data").exists());
    }

    #[test]
    fn a_sketch_that_is_saved_anew_gets_the_files_too() {
        let place = a_place("data-given");
        let sketch = place.join("mine.rs");
        let brought = Files::With(vec![("index.html".to_string(), "theirs".to_string())]);
        assert_eq!(give(&brought, &sketch).unwrap(), 1);
        std::fs::write(folder_of(&sketch).join("index.html"), "mine").unwrap();
        // What is there is the person's own.
        assert_eq!(give(&brought, &sketch).unwrap(), 0);
        assert_eq!(std::fs::read_to_string(folder_of(&sketch).join("index.html")).unwrap(), "mine");
        let copy = place.join("copy.rs");
        assert_eq!(give(&Files::In(folder_of(&sketch)), &copy).unwrap(), 1);
        assert_eq!(give(&Files::In(folder_of(&copy)), &copy).unwrap(), 0);
        assert_eq!(give(&Files::None, &copy).unwrap(), 0);
    }

    #[test]
    fn a_new_file_of_every_kind_has_its_own_ending() {
        for kind in Kind::TO_BEGIN {
            assert_eq!(Kind::of(kind.first_name()), kind, "{}", kind.first_name());
            assert!(kind.first_name().ends_with(&format!(".{}", kind.ending())));
            assert!(kind.is_text());
            assert!(kind.about().ends_with('.') && kind.about().len() < 120, "{}", kind.about());
        }
        let page = Kind::Page.begins_as();
        assert!(page.starts_with("<!DOCTYPE html>") && page.contains("viewport"));
        assert!(serde_json::from_str::<serde_json::Value>(Kind::Json.begins_as()).is_ok());
    }
}
