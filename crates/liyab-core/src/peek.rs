//! Looking inside a word: where a thing that a program names is written.
//!
//! A student reads `board.led.toggle()` and may wonder what `toggle` does, and how. The
//! editors they will use later answer that at the word itself: peek at its definition,
//! go to it, step into it. This is the knowledge behind the same in Liyab. Given a place
//! in a sketch it says which word is there and where that word is written: in the sketch
//! itself (a function, a constant, a `let`), or in the Liyab libraries, whose source is
//! beside every sketch that uses them.
//!
//! The Rust of the sketch and of the libraries is read with `syn`, as the simulator
//! reads it, so a definition is found as the compiler would find it and not by looking
//! for text. What kind of thing a name stands for is worked out as far as a sketch of the
//! libraries needs: `board` was made by `Board::start()`, so it is a `Board`; `board.led`
//! is the field `led` of a `Board`, which is a `Light`; so `toggle` there is the `toggle`
//! of `Light` and not the one of `Pin`. Where that cannot be worked out, every thing of
//! that name is given, and the student chooses.
//!
//! What comes from Rust itself or from another crate has no source here, and that is
//! said: nothing is made up.
//!
//! The owner asked for this on 14 December 2026: "the ability to peek a function, just
//! like Visual Studio does it. like the step into, go to, like those."

use crate::boards::{Board, Family};
use crate::project;
use syn::spanned::Spanned;
use syn::{Attribute, Expr, Fields, ImplItem, Item, Lit, Meta, ReturnType, TraitItem, Type};

/// What a name stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A function that stands alone: `wait_ms`.
    Function,
    /// A function of a part, asked of one that exists: `light.toggle()`.
    Method,
    /// A function of a part that is called by the name of the part: `Servo::new`.
    Maker,
    Struct,
    Enum,
    /// One of the things an enum can be: `I2cError::NoAnswer`.
    Variant,
    /// A value a part holds: `board.led`.
    Field,
    Constant,
    Static,
    /// A name made with `let`, or handed to a function.
    Variable,
    Macro,
    /// Another name for a type.
    Alias,
    Trait,
}

impl Kind {
    /// What it is, in the words a student reads.
    pub fn words(self) -> &'static str {
        match self {
            Kind::Function => "a function",
            Kind::Method => "a function of",
            Kind::Maker => "a function that belongs to",
            Kind::Struct => "a part",
            Kind::Enum => "one of several",
            Kind::Variant => "one of the things that can be a",
            Kind::Field => "a value held by",
            Kind::Constant => "a fixed value",
            Kind::Static => "a value that lives as long as the program",
            Kind::Variable => "a name made in this sketch",
            Kind::Macro => "a macro",
            Kind::Alias => "another name for a type",
            Kind::Trait => "a trait",
        }
    }

    /// Whether it belongs to a part, and is reached through one.
    fn is_of_a_part(self) -> bool {
        matches!(self, Kind::Method | Kind::Maker | Kind::Field | Kind::Variant)
    }
}

/// The name the sketch has among the files: it has none, it is simply the sketch.
pub const SKETCH: &str = "";

/// A place where something is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    pub kind: Kind,
    pub name: String,
    /// The part it belongs to, for what belongs to one: `Light` for `toggle`.
    pub owner: String,
    /// The file it is in: `SKETCH` for the sketch, or a file of the Liyab libraries.
    pub file: String,
    /// The line its name is on, and the first and last line of the whole of it with what
    /// is written over it. Counted from one.
    pub line: usize,
    pub first: usize,
    pub last: usize,
    /// Its head as it is written: `pub fn toggle(&mut self)`.
    pub head: String,
    /// What is written over it for a reader. Paragraphs are parted by an empty line.
    pub says: String,
    /// The kind of thing it gives or is, where that is a part: `Light` for `board.led`,
    /// `Board` for `Board::start()`. Empty where it gives a plain value or nothing.
    pub gives: String,
}

impl Definition {
    /// Whether it is in the sketch itself, where the cursor can go to it.
    pub fn in_the_sketch(&self) -> bool {
        self.file == SKETCH
    }

    /// Where it is, in words: "in this sketch, line 8", "in the Liyab libraries
    /// (lib.rs, line 321)".
    pub fn place(&self) -> String {
        if self.in_the_sketch() {
            format!("in this sketch, line {}", self.line)
        } else {
            format!("in the Liyab libraries ({}, line {})", self.file, self.line)
        }
    }

    /// What it is and whose, in a few words: "a function of Light", "a fixed value".
    pub fn what(&self) -> String {
        if self.kind.is_of_a_part() && !self.owner.is_empty() {
            format!("{} {}", self.kind.words(), self.owner)
        } else {
            self.kind.words().to_string()
        }
    }

    /// The first sentence of what is written over it.
    pub fn first_sentence(&self) -> &str {
        let first = self.says.split("\n\n").next().unwrap_or("");
        match first.find(". ") {
            Some(at) => &first[..=at],
            None => first,
        }
    }
}

/// What is written over an item for a reader, as sentences.
fn said(attrs: &[Attribute]) -> String {
    let mut paragraphs: Vec<String> = vec![String::new()];
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        let Meta::NameValue(pair) = &attr.meta else {
            continue;
        };
        let Expr::Lit(value) = &pair.value else {
            continue;
        };
        let Lit::Str(text) = &value.lit else {
            continue;
        };
        let line = text.value();
        let line = line.trim();
        if line.is_empty() {
            paragraphs.push(String::new());
        } else {
            let last = paragraphs.last_mut().expect("there is always one");
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(line);
        }
    }
    paragraphs.retain(|paragraph| !paragraph.is_empty());
    paragraphs.join("\n\n")
}

/// The name of the part a type is, where it is one: `Light` for `Light`, `&mut Light`
/// and `Option<Light>`, and the part itself for `Self`.
fn part_of(kind: &Type, owner: &str) -> String {
    match kind {
        Type::Reference(reference) => part_of(&reference.elem, owner),
        Type::Paren(inner) => part_of(&inner.elem, owner),
        Type::Path(path) => {
            let Some(last) = path.path.segments.last() else {
                return String::new();
            };
            let name = last.ident.to_string();
            match name.as_str() {
                "Self" => owner.to_string(),
                // What may be there, or may have failed: the thing itself is what is meant.
                "Option" | "Result" => match &last.arguments {
                    syn::PathArguments::AngleBracketed(inside) => inside
                        .args
                        .iter()
                        .find_map(|arg| match arg {
                            syn::GenericArgument::Type(inner) => Some(part_of(inner, owner)),
                            _ => None,
                        })
                        .unwrap_or_default(),
                    _ => String::new(),
                },
                _ if name.chars().next().is_some_and(char::is_uppercase) => name,
                _ => String::new(),
            }
        }
        _ => String::new(),
    }
}

/// The head of an item as it is written, from the line its name is on to where its body
/// opens or it ends.
fn head_at(source: &str, line: usize) -> String {
    let mut head = String::new();
    for text in source.lines().skip(line.saturating_sub(1)).take(8) {
        let text = text.trim();
        let (part, done) = match text.find(['{', ';']) {
            // A struct with no fields and a constant end in a semicolon, which is kept
            // off: the head is how the thing is named, not a whole line of a program.
            Some(at) => (&text[..at], true),
            None => (text, false),
        };
        if !head.is_empty() && !part.is_empty() {
            head.push(' ');
        }
        head.push_str(part.trim());
        if done {
            break;
        }
    }
    head
}

struct Reader<'a> {
    file: &'a str,
    source: &'a str,
    found: Vec<Definition>,
}

impl Reader<'_> {
    #[allow(clippy::too_many_arguments)]
    fn add<T: Spanned + ?Sized>(
        &mut self,
        kind: Kind,
        name: &syn::Ident,
        owner: &str,
        whole: &T,
        attrs: &[Attribute],
        gives: String,
    ) {
        let line = name.span().start().line;
        let span = whole.span();
        self.found.push(Definition {
            kind,
            name: name.to_string(),
            owner: owner.to_string(),
            file: self.file.to_string(),
            line,
            first: span.start().line.min(line),
            last: span.end().line.max(line),
            head: head_at(self.source, line),
            says: said(attrs),
            gives,
        });
    }

    fn item(&mut self, item: &Item) {
        match item {
            Item::Fn(function) => {
                let gives = match &function.sig.output {
                    ReturnType::Type(_, kind) => part_of(kind, ""),
                    ReturnType::Default => String::new(),
                };
                self.add(Kind::Function, &function.sig.ident, "", function, &function.attrs, gives);
            }
            Item::Struct(part) => {
                let name = part.ident.to_string();
                self.add(Kind::Struct, &part.ident, "", part, &part.attrs, name.clone());
                if let Fields::Named(fields) = &part.fields {
                    for field in &fields.named {
                        if let Some(ident) = &field.ident {
                            self.add(Kind::Field, ident, &name, field, &field.attrs, part_of(&field.ty, &name));
                        }
                    }
                }
            }
            Item::Enum(several) => {
                let name = several.ident.to_string();
                self.add(Kind::Enum, &several.ident, "", several, &several.attrs, name.clone());
                for variant in &several.variants {
                    self.add(Kind::Variant, &variant.ident, &name, variant, &variant.attrs, name.clone());
                }
            }
            Item::Const(constant) => {
                let gives = part_of(&constant.ty, "");
                self.add(Kind::Constant, &constant.ident, "", constant, &constant.attrs, gives);
            }
            Item::Static(fixed) => {
                let gives = part_of(&fixed.ty, "");
                self.add(Kind::Static, &fixed.ident, "", fixed, &fixed.attrs, gives);
            }
            Item::Type(alias) => {
                let gives = part_of(&alias.ty, "");
                self.add(Kind::Alias, &alias.ident, "", alias, &alias.attrs, gives);
            }
            Item::Trait(shared) => {
                let name = shared.ident.to_string();
                self.add(Kind::Trait, &shared.ident, "", shared, &shared.attrs, String::new());
                for inner in &shared.items {
                    if let TraitItem::Fn(function) = inner {
                        self.add(Kind::Method, &function.sig.ident, &name, function, &function.attrs, String::new());
                    }
                }
            }
            Item::Macro(written) => {
                if let Some(name) = &written.ident {
                    self.add(Kind::Macro, name, "", written, &written.attrs, String::new());
                }
            }
            Item::Impl(block) => {
                let owner = part_of(&block.self_ty, "");
                for inner in &block.items {
                    match inner {
                        ImplItem::Fn(function) => {
                            let kind = if function.sig.receiver().is_some() {
                                Kind::Method
                            } else {
                                Kind::Maker
                            };
                            let gives = match &function.sig.output {
                                ReturnType::Type(_, kind) => part_of(kind, &owner),
                                ReturnType::Default => String::new(),
                            };
                            self.add(kind, &function.sig.ident, &owner, function, &function.attrs, gives);
                        }
                        ImplItem::Const(constant) => {
                            let gives = part_of(&constant.ty, &owner);
                            self.add(Kind::Constant, &constant.ident, &owner, constant, &constant.attrs, gives);
                        }
                        _ => {}
                    }
                }
            }
            Item::Mod(module) => {
                // The tests of a file are no part of what a sketch can name.
                let for_tests = module.ident == "tests";
                if let (Some((_, items)), false) = (&module.content, for_tests) {
                    for inner in items {
                        self.item(inner);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Everything of one file that a name can stand for. None when the file is not Rust
/// that can be read as it is: a sketch in the middle of being typed.
///
/// It is read where there is room for it (`room`): a sketch nested deeper than is read
/// there counts as one that cannot be read, and is looked into by its lines. A file of the
/// libraries is read as long as it is.
fn read(file: &str, source: &str) -> Option<Vec<Definition>> {
    let everything = |parsed: &syn::File| {
        let mut reader = Reader {
            file,
            source,
            found: Vec::new(),
        };
        for item in &parsed.items {
            reader.item(item);
        }
        reader.found
    };
    if file == SKETCH {
        crate::room::read(source, everything)
    } else {
        crate::room::read_our_own(source, everything)
    }
}

/// What can be found by reading lines alone, for a sketch that does not read as Rust at
/// the moment: its functions, constants and types, by the line that begins them.
fn read_roughly(source: &str) -> Vec<Definition> {
    let mut found = Vec::new();
    for (index, text) in source.lines().enumerate() {
        let code = text.split("//").next().unwrap_or("").trim();
        let code = code.strip_prefix("pub ").unwrap_or(code);
        for (word, kind) in [
            ("fn ", Kind::Function),
            ("async fn ", Kind::Function),
            ("const ", Kind::Constant),
            ("static ", Kind::Static),
            ("struct ", Kind::Struct),
            ("enum ", Kind::Enum),
        ] {
            let Some(rest) = code.strip_prefix(word) else {
                continue;
            };
            let rest = rest.strip_prefix("mut ").unwrap_or(rest);
            let name: String = rest
                .chars()
                .take_while(|letter| letter.is_ascii_alphanumeric() || *letter == '_')
                .collect();
            if name.is_empty() {
                continue;
            }
            found.push(Definition {
                kind,
                name,
                owner: String::new(),
                file: SKETCH.to_string(),
                line: index + 1,
                first: index + 1,
                last: index + 1,
                head: head_at(source, index + 1),
                says: String::new(),
                gives: String::new(),
            });
            break;
        }
    }
    found
}

/// The sketch and the libraries beside it, read: everything a word of the sketch can
/// stand for that Liyab has the source of.
pub struct Index {
    /// Each file by its name, with its text. The sketch is first, and is named `SKETCH`.
    files: Vec<(String, String)>,
    all: Vec<Definition>,
}

impl Index {
    /// Reads a sketch, and the Liyab libraries as they are for a board. The libraries
    /// are read whether the sketch uses them or not: a sketch that does not will find
    /// nothing in them, since it names nothing of theirs.
    pub fn of(sketch: &str, board: &Board) -> Index {
        let mut files = vec![(SKETCH.to_string(), sketch.to_string())];
        let mut all = match read(SKETCH, sketch) {
            Some(found) => found,
            None => read_roughly(sketch),
        };
        let libraries = libraries_for(board);
        files.extend(libraries.0.iter().cloned());
        all.extend(libraries.1.iter().cloned());
        Index { files, all }
    }

    /// The text of a file, by its name.
    pub fn text(&self, file: &str) -> &str {
        self.files
            .iter()
            .find(|(name, _)| name == file)
            .map_or("", |(_, text)| text.as_str())
    }

    /// The lines of a definition as they are written, with what is written over it.
    pub fn lines(&self, definition: &Definition) -> String {
        self.text(&definition.file)
            .lines()
            .skip(definition.first.saturating_sub(1))
            .take(definition.last + 1 - definition.first)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Everything of that name, in the order of the files: the sketch first.
    fn named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Definition> + 'a {
        self.all.iter().filter(move |definition| definition.name == name)
    }

    /// What a part has under a name: its function, its field, one of the things it can be.
    fn of_part(&self, owner: &str, name: &str) -> Option<&Definition> {
        self.all.iter().find(|definition| {
            definition.name == name && definition.kind.is_of_a_part() && definition.owner == owner
        })
    }
}

/// The files of the Liyab libraries as they are for a board, and everything in them
/// that has a name.
type Libraries = (Vec<(String, String)>, Vec<Definition>);

/// The libraries for a board, read. They are read once for each board and kept: they do
/// not change while Liyab runs, and the editor asks for them at every key that is typed.
fn libraries_for(board: &Board) -> std::sync::Arc<Libraries> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};
    static READ: OnceLock<Mutex<HashMap<&'static str, Arc<Libraries>>>> = OnceLock::new();
    let kept = READ.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(found) = kept.lock().ok().and_then(|kept| kept.get(board.id).cloned()) {
        return found;
    }
    let mut files = Vec::new();
    let family = match board.family {
        Family::EspRiscv | Family::EspXtensa => Some("esp.rs"),
        Family::Rp => Some("rp.rs"),
        Family::Stm32 => Some("stm.rs"),
        _ => None,
    };
    if project::has_kit(board) {
        for name in ["lib.rs", "parts.rs", "serial.rs", "soft_i2c.rs"] {
            if let Some(text) = project::kit_source(name) {
                files.push((name.to_string(), text.to_string()));
            }
        }
        if let Ok(text) = project::kit_board_rs(board) {
            files.push(("board.rs".to_string(), text));
        }
        if let Some(text) = family.and_then(project::kit_source) {
            files.push((family.unwrap_or_default().to_string(), text.to_string()));
        }
    }
    let mut all = Vec::new();
    for (name, text) in &files {
        if let Some(found) = read(name, text) {
            all.extend(found);
        }
    }
    let read = Arc::new((files, all));
    if let Ok(mut kept) = kept.lock() {
        kept.insert(board.id, read.clone());
    }
    read
}

/// Where a word is being typed, by what stands before it: which words can be meant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// After a dot: the part the dot is asked of, `Light` for `board.led.`. Empty when
    /// it could not be worked out which part that is.
    Of(String),
    /// After `Owner::`, and the owner.
    Under(String),
    /// It stands alone.
    Alone,
}

impl Index {
    /// Where the word that begins at a byte of the sketch is being typed.
    pub fn place(&self, from: usize) -> Place {
        let finder = Finder {
            index: self,
            source: self.text(SKETCH),
            file: SKETCH,
        };
        let from = crate::edit::settled(finder.source, from);
        match before(finder.source, from) {
            Before::Dot(chain) if chain == "self" => Place::Of(finder.part_around(from)),
            Before::Dot(chain) => Place::Of(finder.part_of_chain(&chain, from, DEEP)),
            Before::Path(owner) => Place::Under(owner),
            Before::Nothing => Place::Alone,
        }
    }

    /// What a part has under one name: its function, its field, one of the things it can be.
    pub(crate) fn of_a_part(&self, owner: &str, name: &str) -> Option<&Definition> {
        self.of_part(owner, name)
    }

    /// Everything a part has under its name: its functions, its values, what it can be.
    pub fn of_the_part<'a>(&'a self, owner: &'a str) -> impl Iterator<Item = &'a Definition> + 'a {
        self.all
            .iter()
            .filter(move |definition| definition.kind.is_of_a_part() && definition.owner == owner)
    }

    /// Everything that has a name and belongs to no part: functions, fixed values, parts.
    pub fn standing_alone(&self) -> impl Iterator<Item = &Definition> + '_ {
        self.all.iter().filter(|definition| !definition.kind.is_of_a_part())
    }
}

/// The names made in a sketch above a place, in the function the place is in: with
/// `let`, handed to the function, or the turn of a `for`. The nearest first.
pub fn names_above(source: &str, byte: usize) -> Vec<String> {
    let above = &source[..crate::edit::settled(source, byte)];
    let mut found: Vec<String> = Vec::new();
    let name_at = |text: &str| -> String {
        let text = text.trim_start();
        let text = text.strip_prefix("mut ").unwrap_or(text).trim_start();
        text.chars()
            .take_while(|letter| letter.is_ascii_alphanumeric() || *letter == '_')
            .collect()
    };
    let add = |name: String, found: &mut Vec<String>| {
        if !name.is_empty() && name != "_" && !found.contains(&name) {
            found.push(name);
        }
    };
    for text in above.lines().rev() {
        let code = text.split("//").next().unwrap_or("");
        for (at, _) in code.match_indices("let ") {
            add(name_at(&code[at + 4..]), &mut found);
        }
        if let Some(at) = code.find("for ") {
            if code.contains(" in ") {
                add(name_at(&code[at + 4..]), &mut found);
            }
        }
        if code.contains("fn ") {
            // What it is handed: each name before a colon between its brackets.
            if let (Some(open), Some(close)) = (code.find('('), code.rfind(')')) {
                if open < close {
                    for handed in code[open + 1..close].split(',') {
                        if let Some((name, _)) = handed.split_once(':') {
                            add(name_at(name.trim_start_matches('&')), &mut found);
                        }
                    }
                }
            }
            let begins = code.trim_start();
            if begins.starts_with("fn ") || begins.starts_with("pub fn ") || begins.starts_with("async fn ") {
                // The function the place is in begins here: nothing above is in reach.
                break;
            }
        }
    }
    found
}

/// What stands before a word, and says how it is to be looked for.
#[derive(Debug, PartialEq, Eq)]
enum Before {
    /// Nothing that matters: the word stands alone.
    Nothing,
    /// `Owner::`, and the owner.
    Path(String),
    /// A dot, and what stands before the dot as it is written: `board.led`.
    Dot(String),
}

pub(crate) fn wordy(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// The word at a place in a text: where it begins and ends, in bytes. A place just past
/// the end of a word counts as in it, as a cursor stands after what was typed.
pub fn word_at(source: &str, byte: usize) -> Option<(usize, usize)> {
    let bytes = source.as_bytes();
    let mut at = byte.min(bytes.len());
    if !(at < bytes.len() && wordy(bytes[at])) {
        if at == 0 || !wordy(bytes[at - 1]) {
            return None;
        }
        at -= 1;
    }
    let mut from = at;
    while from > 0 && wordy(bytes[from - 1]) {
        from -= 1;
    }
    let mut to = at;
    while to < bytes.len() && wordy(bytes[to]) {
        to += 1;
    }
    // A number is no name.
    (!bytes[from].is_ascii_digit()).then_some((from, to))
}

/// Where the `<` stands that the `>` at a place closes, when two colons stand before it: `parse::<f32>`. "Less than" has none.
fn opening_angle(bytes: &[u8], closes: usize) -> Option<usize> {
    let mut depth = 0usize;
    for at in (closes.saturating_sub(LONGEST_TYPE)..=closes).rev() {
        match bytes[at] {
            b'>' => depth += 1,
            b'<' => {
                depth -= 1;
                if depth == 0 {
                    return (at >= 2 && &bytes[at - 2..at] == b"::").then_some(at);
                }
            }
            b';' | b'{' | b'}' | b'\n' => return None,
            _ => {}
        }
    }
    None
}

/// What stands before the word that begins at `from`.
fn before(source: &str, from: usize) -> Before {
    let bytes = source.as_bytes();
    let mut at = from.min(bytes.len());
    while at > 0 && bytes[at - 1] == b' ' {
        at -= 1;
    }
    if at >= 2 && &bytes[at - 2..at] == b"::" {
        let end = at - 2;
        let mut start = end;
        while start > 0 && wordy(bytes[start - 1]) {
            start -= 1;
        }
        return Before::Path(source[start..end].to_string());
    }
    if at >= 1 && bytes[at - 1] == b'.' && !(at >= 2 && bytes[at - 2] == b'.') {
        // Back over what the dot is asked of: names, dots, paths, and whatever stands in
        // brackets that close before the dot.
        let end = at - 1;
        let mut start = end;
        let mut depth = 0usize;
        while start > 0 {
            let byte = bytes[start - 1];
            if byte == b')' || byte == b']' {
                depth += 1;
            } else if byte == b'(' || byte == b'[' {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            } else if depth == 0 && byte == b'>' {
                // `text.parse::<f32>()`: what stands between the angle brackets belongs to the word.
                match opening_angle(bytes, start - 1) {
                    Some(opens) => {
                        start = opens;
                        continue;
                    }
                    None => break,
                }
            } else if depth == 0 && !(wordy(byte) || byte == b'.' || byte == b':') {
                break;
            }
            start -= 1;
        }
        return Before::Dot(source[start..end].trim().to_string());
    }
    Before::Nothing
}

/// What the word that begins at `from` is asked of, where a dot stands before it: `name.trim()`.
pub(crate) fn asked_of(source: &str, from: usize) -> Option<String> {
    match before(source, from) {
        Before::Dot(chain) if !chain.is_empty() => Some(chain),
        _ => None,
    }
}

/// The pieces of a chain of dots, cut where a dot stands outside every bracket:
/// `board.i2c(SDA, SCL).scan()` is `board`, `i2c(SDA, SCL)` and `scan()`.
fn links(chain: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut depth = 0usize;
    let mut from = 0;
    for (at, letter) in chain.char_indices() {
        match letter {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            '.' if depth == 0 => {
                found.push(chain[from..at].trim());
                from = at + 1;
            }
            _ => {}
        }
    }
    found.push(chain[from..].trim());
    found
}

/// The name a link calls or reads: `i2c` of `i2c(SDA, SCL)`.
fn name_of(link: &str) -> &str {
    let end = link
        .find(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_' || letter == ':'))
        .unwrap_or(link.len());
    &link[..end]
}

/// The part a type written in a sketch is: `Light` for `&mut Light`, `Option<Light>`.
///
/// A type is a word or a few. One longer than a line is none that says which part a name
/// is, and every `&` and `<` in it is a level for the reader: it is left unread. The rest
/// is read where there is room (`room`), as the sketch is.
fn part_written(text: &str) -> String {
    let text = text.trim();
    if text.len() > LONGEST_TYPE || !crate::room::fits(text) {
        return String::new();
    }
    crate::room::with_room(|| {
        syn::parse_str::<Type>(text)
            .map(|kind| part_of(&kind, ""))
            .unwrap_or_default()
    })
    .unwrap_or_default()
}

/// The longest type that is read to find which part a name is, in bytes.
const LONGEST_TYPE: usize = 200;

/// A name made in a file before a place, and what is known of it.
struct Local {
    line: usize,
    /// The part it is, where that can be worked out.
    part: String,
}

/// How deep one name is followed through the names it was made from.
const DEEP: usize = 6;

struct Finder<'a> {
    index: &'a Index,
    /// The text of the file the word is in.
    source: &'a str,
    file: &'a str,
}

impl Finder<'_> {
    /// The nearest place above `byte` where `name` is made: a `let`, what a pattern
    /// takes out, the turn of a `for`, or something handed to the function.
    fn local(&self, name: &str, byte: usize, deep: usize) -> Option<Local> {
        // Down to the end of the line the place is on: the place may be the very name
        // that the line makes.
        let byte = crate::edit::settled(self.source, byte);
        let end = self.source[byte..].find('\n').map_or(self.source.len(), |more| byte + more);
        let above = &self.source[..end];
        let lines: Vec<&str> = above.lines().collect();
        let is_the_name = |text: &str| {
            text.strip_prefix(name)
                .is_some_and(|rest| !rest.bytes().next().is_some_and(wordy))
        };
        for (index, text) in lines.iter().enumerate().rev() {
            let code = text.split("//").next().unwrap_or("");
            let line = index + 1;
            // `let name`, `let mut name`: with what kind it is, or what it is made from.
            for (at, _) in code.match_indices("let ") {
                let rest = code[at + 4..].trim_start();
                let rest = rest.strip_prefix("mut ").unwrap_or(rest).trim_start();
                if !is_the_name(rest) {
                    continue;
                }
                let after = rest[name.len()..].trim_start();
                let part = if let Some(kind) = after.strip_prefix(':') {
                    part_written(kind.split('=').next().unwrap_or(""))
                } else if let Some(made) = after.strip_prefix('=') {
                    self.part_of_chain(made.trim().trim_end_matches(';'), byte, deep)
                } else {
                    String::new()
                };
                return Some(Local { line, part });
            }
            // `Some(name)` and `Ok(name)`: what the thing after the `=` gives.
            for opener in ["Some(", "Ok("] {
                for (at, _) in code.match_indices(opener) {
                    let rest = code[at + opener.len()..].trim_start();
                    let rest = rest.strip_prefix("mut ").unwrap_or(rest);
                    if !is_the_name(rest) {
                        continue;
                    }
                    let part = code[at..]
                        .split_once('=')
                        .map(|(_, made)| made.trim().trim_end_matches(['{', ' ', ';']).to_string())
                        .map(|made| self.part_of_chain(&made, byte, deep))
                        .unwrap_or_default();
                    return Some(Local { line, part });
                }
            }
            if let Some(at) = code.find("for ") {
                if is_the_name(code[at + 4..].trim_start()) && code.contains(" in ") {
                    return Some(Local { line, part: String::new() });
                }
            }
            // Handed to a function: `name: Kind` between the brackets of a `fn`.
            if code.contains("fn ") {
                for (at, _) in code.match_indices(name) {
                    let starts_a_word = !code[..at].bytes().next_back().is_some_and(wordy);
                    let after = code[at + name.len()..].trim_start();
                    if starts_a_word && after.starts_with(':') && !after.starts_with("::") {
                        let kind = after[1..].split([',', ')']).next().unwrap_or("");
                        return Some(Local { line, part: part_written(kind) });
                    }
                }
                // The function this place is in begins here: nothing above is in reach.
                if code.trim_start().starts_with("fn ") || code.trim_start().starts_with("pub fn ") {
                    return None;
                }
            }
        }
        None
    }

    /// The part a chain of dots comes to, where each step of it can be followed:
    /// `board.led` is a `Light`, `Board::start()` is a `Board`.
    fn part_of_chain(&self, chain: &str, byte: usize, deep: usize) -> String {
        if deep == 0 {
            return String::new();
        }
        let chain = chain.trim().trim_start_matches(['&', '*']).trim();
        let chain = chain.strip_prefix("mut ").unwrap_or(chain).trim();
        let links = links(chain);
        let first = name_of(links[0]);
        let mut part = if let Some((owner, name)) = first.rsplit_once("::") {
            // `Board::start()`, and a path before it that is left off.
            let owner = owner.rsplit("::").next().unwrap_or(owner);
            match self.index.of_part(owner, name) {
                Some(found) => found.gives.clone(),
                None => String::new(),
            }
        } else if links[0].trim_end().ends_with(')') {
            // A function that stands alone, called.
            self.index
                .named(first)
                .find(|found| found.kind == Kind::Function)
                .map(|found| found.gives.clone())
                .unwrap_or_default()
        } else if first.chars().next().is_some_and(char::is_uppercase) && links[0].contains('{') {
            // A part made by naming its fields.
            first.to_string()
        } else {
            self.local(first, byte, deep - 1)
                .map(|local| local.part)
                .unwrap_or_default()
        };
        for link in &links[1..] {
            if part.is_empty() {
                break;
            }
            let name = name_of(link);
            // What only takes the value out of what may hold one leaves the part as it is.
            if matches!(name, "unwrap" | "expect" | "await" | "clone" | "unwrap_or_default") {
                continue;
            }
            part = self
                .index
                .of_part(&part, name)
                .map(|found| found.gives.clone())
                .unwrap_or_default();
        }
        part
    }

    fn find(&self, byte: usize) -> Option<Found> {
        let (from, to) = word_at(self.source, byte)?;
        let word = &self.source[from..to];
        let after = self.source[to..].trim_start();
        let is_a_macro = after.starts_with('!') && !after.starts_with("!=");
        let mut definitions: Vec<Definition> = Vec::new();
        // The files in the order they are looked through: the one the word is in first.
        let ordered = |found: Vec<&Definition>| -> Vec<Definition> {
            let mut found = found;
            found.sort_by_key(|definition| definition.file != self.file);
            found.into_iter().cloned().collect()
        };
        match before(self.source, from) {
            _ if is_a_macro => {
                definitions = ordered(self.index.named(word).filter(|found| found.kind == Kind::Macro).collect());
            }
            Before::Path(owner) => {
                if let Some(found) = self.index.of_part(&owner, word) {
                    definitions.push(found.clone());
                } else {
                    // `sys::wait_us`, `liyab::wait_ms`: the path names where, not whose.
                    let alone: Vec<&Definition> = self
                        .index
                        .named(word)
                        .filter(|found| !found.kind.is_of_a_part())
                        .collect();
                    // In the libraries, `sys` is the file for the chip.
                    let in_the_chip: Vec<&Definition> = alone
                        .iter()
                        .copied()
                        .filter(|found| owner == "sys" && matches!(found.file.as_str(), "esp.rs" | "rp.rs" | "stm.rs"))
                        .collect();
                    definitions = if in_the_chip.is_empty() {
                        ordered(alone).into_iter().take(1).collect()
                    } else {
                        in_the_chip.into_iter().cloned().collect()
                    };
                }
            }
            Before::Dot(chain) => {
                let part = if chain == "self" {
                    // In a function of a part, `self` is that part.
                    self.part_around(from)
                } else {
                    self.part_of_chain(&chain, from, DEEP)
                };
                match self.index.of_part(&part, word) {
                    Some(found) => definitions.push(found.clone()),
                    // Whose it is could not be worked out: every part that has one.
                    None => {
                        definitions = self
                            .index
                            .named(word)
                            .filter(|found| matches!(found.kind, Kind::Method | Kind::Field))
                            .cloned()
                            .collect();
                    }
                }
            }
            Before::Nothing => {
                if let Some(local) = self.local(word, from, DEEP) {
                    definitions.push(Definition {
                        kind: Kind::Variable,
                        name: word.to_string(),
                        owner: String::new(),
                        file: self.file.to_string(),
                        line: local.line,
                        first: local.line,
                        last: local.line,
                        head: self
                            .source
                            .lines()
                            .nth(local.line - 1)
                            .unwrap_or("")
                            .trim()
                            .to_string(),
                        says: String::new(),
                        gives: local.part,
                    });
                } else {
                    let alone: Vec<&Definition> = self
                        .index
                        .named(word)
                        .filter(|found| !found.kind.is_of_a_part())
                        .collect();
                    definitions = if alone.is_empty() {
                        // The name of a function of a part, where it is written.
                        self.index.named(word).cloned().collect()
                    } else {
                        // One name, one thing: the first in the order of the files.
                        ordered(alone).into_iter().take(1).collect()
                    };
                }
            }
        }
        // A thing is not its own definition: the cursor on the name where it is made
        // finds that very place, and that is right, so nothing is taken out here.
        Some(Found {
            word: word.to_string(),
            from,
            to,
            definitions,
        })
    }

    /// The part whose functions are being written round a place in a file: the `impl`
    /// the place is in.
    fn part_around(&self, byte: usize) -> String {
        let above = &self.source[..crate::edit::settled(self.source, byte)];
        above
            .lines()
            .rev()
            .find_map(|text| {
                let code = text.trim_start();
                let rest = code.strip_prefix("impl ")?;
                // `impl Light {` and `impl core::fmt::Display for Tenths {`.
                let owner = rest.split(" for ").last().unwrap_or(rest);
                let owner: String = owner
                    .trim()
                    .chars()
                    .take_while(|letter| letter.is_ascii_alphanumeric() || *letter == '_')
                    .collect();
                (!owner.is_empty()).then_some(owner)
            })
            .unwrap_or_default()
    }
}

/// What was found at a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The word that stands there.
    pub word: String,
    /// Where it stands in its file, in bytes.
    pub from: usize,
    pub to: usize,
    /// Where it is written. Usually one place. Several, when the word is a function of
    /// more than one part and whose it is here could not be worked out. None, when Liyab
    /// has no source for it: it is a word of Rust, or comes from a crate.
    pub definitions: Vec<Definition>,
}

/// The word at a place in a file, and where it is written. `file` is `SKETCH` for the
/// sketch, or the name of a file of the libraries when a word of theirs is looked into
/// in turn. None when no word stands there.
pub fn find(index: &Index, file: &str, byte: usize) -> Option<Found> {
    Finder {
        index,
        source: index.text(file),
        file,
    }
    .find(byte)
}

/// The first place a word stands in the sketch as a word of its own, for a script or a
/// lesson that names the word and not the place.
pub fn first_place(source: &str, word: &str) -> Option<usize> {
    source.match_indices(word).map(|(at, _)| at).find(|at| {
        let before = source[..*at].bytes().next_back();
        let after = source[*at + word.len()..].bytes().next();
        // In a comment the word is being spoken of, not used.
        let line = source[..*at].rsplit('\n').next().unwrap_or("");
        !before.is_some_and(wordy) && !after.is_some_and(wordy) && !line.contains("//")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boards;

    const SKETCH_TEXT: &str = "#![no_std]\n#![no_main]\nuse liyab::prelude::*;\n\nconst PAUSE: u32 = 500;\n\n/// Changes the light and waits.\n///\n/// It is lent the light, and gives it back.\nfn blink(lamp: &mut Light) {\n    lamp.toggle();\n    wait_ms(PAUSE);\n}\n\n#[entry]\nfn main() -> ! {\n    let mut board = Board::start();\n    let mut servo = Servo::new(board.pin(PIN_A));\n    let mut pin = board.output(PIN_B);\n    loop {\n        board.led.toggle();\n        pin.toggle();\n        blink(&mut board.led);\n        servo.turn_to(90, 500);\n        if let Some(reading) = Dht::dht22(board.pin(PIN_C)).read() {\n            println!(\"{}\", reading.temperature);\n        }\n        println!(\"{}\", milsec());\n    }\n}\n";

    fn index() -> Index {
        Index::of(SKETCH_TEXT, boards::find("esp32-c3-supermini").unwrap())
    }

    /// What is found at the `nth` place `text` stands in the sketch, at the letter of
    /// `text` that `word` begins at.
    fn at(index: &Index, text: &str, word: &str) -> Found {
        let place = SKETCH_TEXT.find(text).unwrap_or_else(|| panic!("`{text}` is not in the sketch"));
        let inside = text.find(word).unwrap();
        find(index, SKETCH, place + inside).unwrap_or_else(|| panic!("no word at `{word}`"))
    }

    fn one(found: &Found) -> &Definition {
        assert_eq!(found.definitions.len(), 1, "{}: {:#?}", found.word, found.definitions);
        &found.definitions[0]
    }

    /// A file that is left out is left out without a word: the parts were, for half a day.
    #[test]
    fn every_file_of_the_libraries_is_read() {
        let mut read = 0;
        for board in boards::all().iter().filter(|board| project::has_kit(board)) {
            let libraries = libraries_for(board);
            for (name, _) in &libraries.0 {
                let is_there = libraries.1.iter().any(|found| &found.file == name);
                assert!(is_there, "{}: nothing of {name} is known", board.name);
                read += 1;
            }
        }
        assert!(read > 0);
    }

    #[test]
    fn a_function_of_a_part_is_found_by_whose_it_is() {
        let index = index();
        // `board` was made by Board::start(), its `led` is a Light, so this is the
        // toggle of Light. Pin has a toggle too, and it is not that one.
        let found = at(&index, "board.led.toggle()", "toggle");
        let toggle = one(&found);
        assert_eq!((toggle.kind, toggle.owner.as_str(), toggle.file.as_str()), (Kind::Method, "Light", "lib.rs"));
        assert_eq!(toggle.head, "pub fn toggle(&mut self)");
        assert!(!toggle.says.is_empty());
        assert_eq!(toggle.what(), "a function of Light");
        assert!(toggle.place().starts_with("in the Liyab libraries (lib.rs, line "));
        let shown = index.lines(toggle);
        assert!(shown.contains("pub fn toggle(&mut self)") && shown.trim_end().ends_with('}'), "{shown}");
        assert!(shown.starts_with("    ///"), "what is written over it is shown with it: {shown}");
        // And `pin` was made by board.output(), which gives a Pin.
        let of_pin = at(&index, "pin.toggle()", "toggle");
        assert_eq!(one(&of_pin).owner, "Pin");
        // A light that was lent to a function is a Light there as well.
        assert_eq!(one(&at(&index, "lamp.toggle()", "toggle")).owner, "Light");
        // A part from the other file of the libraries.
        let turn = at(&index, "servo.turn_to(90, 500)", "turn_to");
        assert_eq!((one(&turn).owner.as_str(), one(&turn).file.as_str()), ("Servo", "parts.rs"));
        // What a pattern takes out of what a part gives: a Climate, which holds a temperature.
        let temperature = at(&index, "reading.temperature", "temperature");
        assert_eq!((one(&temperature).kind, one(&temperature).owner.as_str()), (Kind::Field, "Climate"));
    }

    #[test]
    fn what_is_called_by_the_name_of_a_part_and_what_a_part_holds() {
        let index = index();
        let start = at(&index, "Board::start()", "start");
        assert_eq!((one(&start).kind, one(&start).owner.as_str(), one(&start).gives.as_str()), (Kind::Maker, "Board", "Board"));
        assert_eq!(one(&start).what(), "a function that belongs to Board");
        let led = at(&index, "board.led.toggle()", "led");
        assert_eq!((one(&led).kind, one(&led).owner.as_str(), one(&led).gives.as_str()), (Kind::Field, "Board", "Light"));
        let part = at(&index, "Servo::new", "Servo");
        assert_eq!((one(&part).kind, one(&part).file.as_str()), (Kind::Struct, "parts.rs"));
        let maker = at(&index, "Dht::dht22(", "dht22");
        assert_eq!((one(&maker).kind, one(&maker).owner.as_str()), (Kind::Maker, "Dht"));
    }

    #[test]
    fn words_that_stand_alone_are_found_in_the_sketch_first_and_then_in_the_libraries() {
        let index = index();
        let wait = at(&index, "wait_ms(PAUSE)", "wait_ms");
        assert_eq!((one(&wait).kind, one(&wait).file.as_str()), (Kind::Function, "lib.rs"));
        assert_eq!(one(&wait).head, "pub fn wait_ms(milliseconds: u32)");
        // A constant and a function of the sketch itself, with the lines they are on.
        let pause = at(&index, "wait_ms(PAUSE)", "PAUSE");
        assert_eq!((one(&pause).kind, one(&pause).line, one(&pause).in_the_sketch()), (Kind::Constant, 5, true));
        assert_eq!(one(&pause).place(), "in this sketch, line 5");
        let blink = at(&index, "blink(&mut board.led)", "blink");
        let blink = one(&blink);
        assert_eq!((blink.kind, blink.line, blink.first, blink.last), (Kind::Function, 10, 7, 13));
        assert_eq!(blink.says, "Changes the light and waits.\n\nIt is lent the light, and gives it back.");
        assert_eq!(blink.first_sentence(), "Changes the light and waits.");
        assert_eq!(blink.head, "fn blink(lamp: &mut Light)");
        // A name made with let: the line that makes it, and what it is.
        let board = at(&index, "board.led.toggle()", "board");
        assert_eq!((one(&board).kind, one(&board).line, one(&board).gives.as_str()), (Kind::Variable, 17, "Board"));
        assert_eq!(one(&board).head, "let mut board = Board::start();");
        let lamp = at(&index, "lamp.toggle()", "lamp");
        assert_eq!((one(&lamp).kind, one(&lamp).line, one(&lamp).gives.as_str()), (Kind::Variable, 10, "Light"));
        // The name where it is made is that same place.
        let made = at(&index, "let mut board", "board");
        assert_eq!((one(&made).kind, one(&made).line, one(&made).gives.as_str()), (Kind::Variable, 17, "Board"));
        let handed = at(&index, "fn blink(lamp", "lamp");
        assert_eq!((one(&handed).kind, one(&handed).line), (Kind::Variable, 10));
        // A pin by its name is a constant of the file Liyab writes for the board.
        let pin = at(&index, "board.pin(PIN_A)", "PIN_A");
        assert_eq!((one(&pin).kind, one(&pin).file.as_str()), (Kind::Constant, "board.rs"));
        assert!(one(&pin).head.starts_with("pub const PIN_A: u8 = "), "{}", one(&pin).head);
        // A macro, by its mark.
        let print = at(&index, "println!(\"{}\", milsec())", "println");
        assert_eq!((one(&print).kind, one(&print).file.as_str()), (Kind::Macro, "lib.rs"));
    }

    #[test]
    fn what_liyab_has_no_source_for_is_said_to_have_none() {
        let index = index();
        // A word of Rust itself.
        assert!(at(&index, "loop {", "loop").definitions.is_empty());
        assert!(at(&index, "const PAUSE: u32", "u32").definitions.is_empty());
        // No word at all: between two words, and on a number.
        assert!(find(&index, SKETCH, SKETCH_TEXT.find("= 500").unwrap()).is_none());
        assert!(find(&index, SKETCH, SKETCH_TEXT.find("500;").unwrap()).is_none());
        // Just past the end of a word is still that word, as a cursor stands.
        let end = SKETCH_TEXT.find("wait_ms(PAUSE)").unwrap() + "wait_ms".len();
        assert_eq!(find(&index, SKETCH, end).unwrap().word, "wait_ms");
        // A sketch that names nothing of the libraries finds nothing in them.
        let long_way = Index::of("fn main() { let x = thing.toggle(); }", boards::find("esp32-c3-supermini").unwrap());
        let found = find(&long_way, SKETCH, 24).unwrap();
        assert_eq!(found.word, "thing");
        assert!(found.definitions.is_empty());
    }

    #[test]
    fn a_word_whose_part_cannot_be_worked_out_gives_every_part_that_has_it() {
        let sketch = "fn main() {\n    something().toggle();\n}\n";
        let index = Index::of(sketch, boards::find("esp32-c3-supermini").unwrap());
        let found = find(&index, SKETCH, sketch.find("toggle").unwrap()).unwrap();
        let owners: Vec<&str> = found.definitions.iter().map(|found| found.owner.as_str()).collect();
        assert!(owners.contains(&"Light") && owners.contains(&"Pin"), "{owners:?}");
    }

    #[test]
    fn a_word_inside_the_libraries_is_looked_into_in_turn() {
        let index = index();
        // In lib.rs, wait_ms is written with the word of the chip underneath it.
        let lib = index.text("lib.rs");
        let wait = lib.find("pub fn wait_ms").expect("the library has wait_ms");
        let inside = lib[wait..].find("microsec()").expect("wait_ms reads the clock") + wait;
        let found = find(&index, "lib.rs", inside).unwrap();
        assert_eq!(found.word, "microsec");
        assert_eq!(found.definitions.len(), 1);
        assert_eq!(found.definitions[0].file, "lib.rs", "its own file is looked in first");
        // And what lib.rs asks of the chip is found in the file for this chip.
        let asked = lib.find("sys::wait_us").expect("the library asks the chip to wait") + "sys::".len();
        let found = find(&index, "lib.rs", asked).unwrap();
        assert!(found.definitions.iter().all(|found| found.file == "esp.rs"), "{:?}", found.definitions);
        assert!(!found.definitions.is_empty(), "sys::{} is not in esp.rs", found.word);
        // Inside a function of a part, `self.` is that part.
        let light = lib.find("impl Light").unwrap();
        let shown = lib[light..].find("self.show()").expect("a light shows itself") + light + "self.".len();
        let found = find(&index, "lib.rs", shown).unwrap();
        assert_eq!((found.word.as_str(), found.definitions[0].owner.as_str()), ("show", "Light"));
        // The same sketch on another chip reads the file of that chip.
        let pico = Index::of(SKETCH_TEXT, boards::find("pico").unwrap());
        let found = find(&pico, "lib.rs", asked).unwrap();
        assert!(found.definitions.iter().all(|found| found.file == "rp.rs"));
    }

    #[test]
    fn a_sketch_that_is_being_typed_still_finds_what_its_lines_begin() {
        // An open bracket that is never closed: no Rust to read, and still its function
        // and its constant are found by their lines, and the libraries as ever.
        let broken = "const PAUSE: u32 = 500;\nfn blink(lamp: &mut Light) {\n    lamp.toggle(;\n}\nfn main() {\n    wait_ms(PAUSE);\n    blink(\n}\n";
        let index = Index::of(broken, boards::find("esp32-c3-supermini").unwrap());
        let pause = find(&index, SKETCH, broken.rfind("PAUSE").unwrap()).unwrap();
        assert_eq!((pause.definitions[0].kind, pause.definitions[0].line), (Kind::Constant, 1));
        let blink = find(&index, SKETCH, broken.rfind("blink").unwrap()).unwrap();
        assert_eq!((blink.definitions[0].kind, blink.definitions[0].line), (Kind::Function, 2));
        let wait = find(&index, SKETCH, broken.find("wait_ms").unwrap()).unwrap();
        assert_eq!(wait.definitions[0].file, "lib.rs");
        let toggle = find(&index, SKETCH, broken.find("toggle").unwrap()).unwrap();
        assert_eq!(toggle.definitions[0].owner, "Light");
    }

    #[test]
    fn a_sketch_nested_deeper_than_is_read_is_looked_into_by_its_lines() {
        // Four hundred `if` inside each other ended Liyab on 21 December 2026, with Peek
        // and with Rename: "has overflowed its stack". Now such a sketch is not read as
        // Rust, and what its lines begin with is still found.
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        let deep = format!(
            "#![no_std]\n#![no_main]\nuse liyab::prelude::*;\nconst PAUSE: u32 = 500;\n#[entry]\nfn main() -> ! {{\n    let mut board = Board::start();\n    {}board.led.toggle();{}\n    loop {{}}\n}}\n",
            "if true {".repeat(400),
            "}".repeat(400)
        );
        assert!(!crate::room::fits(&deep));
        let index = Index::of(&deep, board);
        let found = find(&index, SKETCH, deep.find("PAUSE").unwrap()).expect("the word is there");
        assert_eq!(found.definitions.len(), 1);
        assert_eq!((found.definitions[0].kind, found.definitions[0].line), (Kind::Constant, 4));
        // A word of the libraries is found in a sketch that is not read, as in any other.
        let toggled = find(&index, SKETCH, deep.find("toggle").unwrap()).expect("toggle is a word");
        assert!(!toggled.definitions.is_empty());
        // As deep as is read: it is read as Rust, and let go of, on a stack of its own.
        let shallower = deep.replace(&"if true {".repeat(400), &"if true {".repeat(200)).replace(&"}".repeat(400), &"}".repeat(200));
        assert!(crate::room::fits(&shallower));
        assert!(read(SKETCH, &shallower).is_some());
        // A type as long as a page says nothing of a part, and ends nothing either.
        assert_eq!(part_written(&format!("{}u8", "&".repeat(5_000))), "");
        assert_eq!(part_written(&format!("{}Light", "&".repeat(150))), "Light");
        assert_eq!(part_written("&mut Light"), "Light");
        assert_eq!(part_written("Option<Light>"), "Light");
    }

    #[test]
    fn a_word_is_found_by_its_name_where_it_first_stands() {
        assert_eq!(first_place(SKETCH_TEXT, "toggle"), SKETCH_TEXT.find("toggle"));
        // Not inside another word, and not where a comment speaks of it.
        let text = "// wait_ms is below\nfn wait_ms_twice() {}\nwait_ms(5);\n";
        assert_eq!(first_place(text, "wait_ms"), Some(text.rfind("wait_ms").unwrap()));
        assert_eq!(first_place(text, "nothing"), None);
    }

    #[test]
    fn a_place_inside_a_letter_or_past_the_end_ends_nothing() {
        // A place that was kept while the text changed may stand inside a letter of more
        // than one byte, or past the end. Handed such a place, these cut the text there,
        // and that ends a program (found on 21 December 2026, by places chosen at random;
        // the editor was not found to hand one over). Now every place there is, and four
        // past the last, is asked of each.
        let text = "//! Ang ilaw ni Ni\u{f1}o \u{1f525}\nfn main() {\n    let count = 1; // ni\u{f1}a\n    let mut board = Board::start();\n    board.led.\u{f1}\n    self.\u{f1}\n}\n";
        let index = Index::of(text, boards::find("esp32-c3-supermini").unwrap());
        for byte in 0..text.len() + 4 {
            let _ = names_above(text, byte);
            let _ = index.place(byte);
            let _ = word_at(text, byte);
            let _ = find(&index, SKETCH, byte);
        }
        // Past the end is the end, and inside a letter is before it.
        assert_eq!(names_above(text, text.len() + 100), names_above(text, text.len()));
        let inside = text.find('\u{1f525}').unwrap() + 2;
        assert_eq!(names_above(text, inside), names_above(text, inside - 2));
        assert_eq!(index.place(text.len() + 3), index.place(text.len()));
        // And what stood there before is found as it was.
        let dot = text.find("board.led.").unwrap() + "board.led.".len();
        assert_eq!(index.place(dot), Place::Of("Light".to_string()));
        assert_eq!(names_above(text, dot), ["board", "count"]);
    }
}
