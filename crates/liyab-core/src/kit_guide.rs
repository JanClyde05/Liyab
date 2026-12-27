//! What the Liyab libraries can do, read from their own source.
//!
//! The libraries are a crate of their own, the kit, written beside every sketch that uses
//! it. Its source has a sentence over every word a sketch can call. This module reads
//! those sentences, so that the Libraries list, Ask and the guide in `docs/LIBRARIES.md`
//! say what the code says and cannot fall behind it. A test holds every word to having a
//! sentence, and another holds the guide on disk to what is read here.

use crate::boards;
use crate::project::{self, KitLibrary, KIT_BOARD_GROUP, KIT_LIBRARIES, KIT_LINE};
use crate::{examples, lessons};
use std::sync::OnceLock;
use syn::spanned::Spanned;
use syn::{Attribute, Expr, Fields, FnArg, ImplItem, Item, Lit, Meta, ReturnType, Visibility};

/// How a word is used in a sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// It makes the part: `Servo::new(pin)`.
    Makes,
    /// It is asked of a part that exists: `servo.turn_to(90, 500)`.
    Does,
    /// It is a value the part holds: `reading.temperature`.
    Holds,
    /// It is one of the things the part can be: `I2cError::NoAnswer`.
    OneOf,
    /// It stands alone: `wait_ms(500)`.
    Alone,
}

/// One word of the libraries, with what the source says of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub kind: Kind,
    /// The part it belongs to. Empty for a word that stands alone.
    pub owner: String,
    pub name: String,
    /// As a sketch writes it: `servo.turn_to(degrees: u32, hold_ms: u32)`.
    pub written: String,
    /// What the source says of it.
    pub says: String,
}

/// A part a sketch can name: `Servo`, `Light`, `I2c`. The words that stand alone are
/// kept under a part with no name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    /// What the source says of the part: what it is, and under that what it needs.
    pub says: String,
    /// Whether `{}` prints it.
    pub prints: bool,
    pub words: Vec<Word>,
}

/// The files of the kit that hold what a sketch can name. The others are the same words
/// written once for each kind of chip.
const READ: &[&str] = &["lib.rs", "serial.rs", "soft_i2c.rs", "parts.rs"];

/// The text of a piece of source as it was written, on one line.
fn source<T: Spanned + ?Sized>(piece: &T) -> String {
    piece
        .span()
        .source_text()
        .map(|text| text.split_whitespace().collect::<Vec<_>>().join(" "))
        .unwrap_or_default()
}

/// A type as a sketch meets it. A part on the bus is written for any bus (`Bh1750<B>`),
/// and a sketch hands it `&bus`. A part on a pin takes the pin or its number, and is shown
/// with the pin.
fn tidy(kind: &str) -> String {
    let kind = kind.replace("<B>", "").replace(" + '_", "").replace("impl PinOrNumber", "Pin");
    if kind == "B" {
        "&I2c".to_string()
    } else {
        kind
    }
}

/// The sentences written over a piece of source. A blank line between them stays one.
fn sentences(attrs: &[Attribute]) -> String {
    let mut paragraphs = vec![String::new()];
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("doc")) {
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
            continue;
        }
        let paragraph = paragraphs.last_mut().expect("there is always one");
        if !paragraph.is_empty() {
            paragraph.push(' ');
        }
        paragraph.push_str(line);
    }
    paragraphs.retain(|paragraph| !paragraph.is_empty());
    paragraphs.join("\n\n")
}

fn open(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

/// Whether the source keeps a thing out of its own documentation.
fn hidden(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("doc")
            && matches!(&attr.meta, Meta::List(list) if list.tokens.to_string().contains("hidden"))
    })
}

/// The name a sketch gives a part of this kind: `servo` for a `Servo`.
pub fn handle(owner: &str) -> String {
    match owner {
        "I2c" => return "bus".to_string(),
        "Tenths" => return "value".to_string(),
        "Analog" => return "knob".to_string(),
        "Pwm" => return "lamp".to_string(),
        "Serial" => return "module".to_string(),
        "Ads1115" => return "converter".to_string(),
        "Ina219" => return "meter".to_string(),
        "Climate" | "Weather" | "Motion" => return "reading".to_string(),
        "IrCode" => return "code".to_string(),
        _ => {}
    }
    let mut name = String::new();
    let mut before: Option<char> = None;
    for letter in owner.chars() {
        if letter.is_ascii_uppercase() && before.is_some_and(|b| b.is_ascii_lowercase()) {
            name.push('_');
        }
        name.push(letter.to_ascii_lowercase());
        before = Some(letter);
    }
    name
}

fn part_in<'a>(parts: &'a mut Vec<Part>, name: &str) -> &'a mut Part {
    let at = match parts.iter().position(|part| part.name == name) {
        Some(at) => at,
        None => {
            parts.push(Part {
                name: name.to_string(),
                ..Part::default()
            });
            parts.len() - 1
        }
    };
    &mut parts[at]
}

fn word_of(owner: &str, sig: &syn::Signature, attrs: &[Attribute]) -> Word {
    let name = sig.ident.to_string();
    let mut asked_of_a_part = false;
    let mut given = Vec::new();
    for input in &sig.inputs {
        match input {
            FnArg::Receiver(_) => asked_of_a_part = true,
            FnArg::Typed(typed) => {
                let what = source(typed.pat.as_ref());
                let what = what.strip_prefix("mut ").unwrap_or(&what).to_string();
                given.push(format!("{what}: {}", tidy(&source(typed.ty.as_ref()))));
            }
        }
    }
    let gives = match &sig.output {
        ReturnType::Default => String::new(),
        ReturnType::Type(_, kind) => format!(" -> {}", tidy(&source(kind.as_ref()))),
    };
    let (kind, before) = if owner.is_empty() {
        (Kind::Alone, String::new())
    } else if asked_of_a_part {
        (Kind::Does, format!("{}.", handle(owner)))
    } else {
        (Kind::Makes, format!("{owner}::"))
    };
    Word {
        kind,
        owner: owner.to_string(),
        written: format!("{before}{name}({}){gives}", given.join(", ")),
        name,
        says: sentences(attrs),
    }
}

/// The name of the type an `impl` is for: `Bh1750` for `impl<B: I2c> Bh1750<B>`.
fn owner_of(kind: &syn::Type) -> Option<String> {
    match kind {
        syn::Type::Path(path) => path.path.segments.last().map(|last| last.ident.to_string()),
        syn::Type::Reference(reference) => owner_of(&reference.elem),
        _ => None,
    }
}

fn read_item(item: &Item, parts: &mut Vec<Part>) {
    match item {
        Item::Struct(it) if open(&it.vis) && !hidden(&it.attrs) => {
            let name = it.ident.to_string();
            let mut words = Vec::new();
            if let Fields::Named(fields) = &it.fields {
                for field in fields.named.iter().filter(|field| open(&field.vis)) {
                    let Some(ident) = &field.ident else {
                        continue;
                    };
                    words.push(Word {
                        kind: Kind::Holds,
                        owner: name.clone(),
                        name: ident.to_string(),
                        written: format!("{}.{ident}: {}", handle(&name), tidy(&source(&field.ty))),
                        says: sentences(&field.attrs),
                    });
                }
            }
            let part = part_in(parts, &name);
            part.says = sentences(&it.attrs);
            part.words.extend(words);
        }
        Item::Enum(it) if open(&it.vis) && !hidden(&it.attrs) => {
            let name = it.ident.to_string();
            let words: Vec<Word> = it
                .variants
                .iter()
                .map(|variant| Word {
                    kind: Kind::OneOf,
                    owner: name.clone(),
                    name: variant.ident.to_string(),
                    written: format!("{name}::{}", variant.ident),
                    says: sentences(&variant.attrs),
                })
                .collect();
            let part = part_in(parts, &name);
            part.says = sentences(&it.attrs);
            part.words.extend(words);
        }
        Item::Impl(it) => {
            let Some(owner) = owner_of(&it.self_ty) else {
                return;
            };
            match &it.trait_ {
                None => {
                    let words: Vec<Word> = it
                        .items
                        .iter()
                        .filter_map(|inside| match inside {
                            ImplItem::Fn(f)
                                if open(&f.vis)
                                    && !hidden(&f.attrs)
                                    && !f.sig.ident.to_string().starts_with('_') =>
                            {
                                Some(word_of(&owner, &f.sig, &f.attrs))
                            }
                            _ => None,
                        })
                        .collect();
                    if !words.is_empty() {
                        part_in(parts, &owner).words.extend(words);
                    }
                }
                Some((_, path, _)) => {
                    let prints = path.segments.last().is_some_and(|last| last.ident == "Display");
                    // Only a part a sketch can name is noted: the kit prints others inside.
                    if prints && parts.iter().any(|part| part.name == owner) {
                        part_in(parts, &owner).prints = true;
                    }
                }
            }
        }
        Item::Fn(it)
            if open(&it.vis) && !hidden(&it.attrs) && !it.sig.ident.to_string().starts_with('_') =>
        {
            let word = word_of("", &it.sig, &it.attrs);
            part_in(parts, "").words.push(word);
        }
        Item::Macro(it) => {
            let Some(ident) = &it.ident else {
                return;
            };
            let exported = it.attrs.iter().any(|attr| attr.path().is_ident("macro_export"));
            if exported && !hidden(&it.attrs) {
                part_in(parts, "").words.push(Word {
                    kind: Kind::Alone,
                    owner: String::new(),
                    name: format!("{ident}!"),
                    written: format!("{ident}!(\"words and {{}}\", value)"),
                    says: sentences(&it.attrs),
                });
            }
        }
        _ => {}
    }
}

fn read() -> Vec<Part> {
    let mut parts = vec![Part::default()];
    for file in READ {
        let Some(text) = project::kit_source(file) else {
            continue;
        };
        let Ok(parsed) = syn::parse_file(text) else {
            continue;
        };
        for item in &parsed.items {
            read_item(item, &mut parts);
        }
    }
    // A word that stands alone and is a library's own is told of with that library, and
    // not among the words of time and printing: `heard` is how a `Line` is got.
    for library in KIT_LIBRARIES.iter().filter(|library| library.word != "println!") {
        for name in library.words_that_stand_alone() {
            let Some(at) = parts[0].words.iter().position(|word| word.name == name) else {
                continue;
            };
            let Some(home) = parts.iter().position(|part| part.name == library.word) else {
                continue;
            };
            let mut word = parts[0].words.remove(at);
            word.owner = library.word.to_string();
            parts[home].words.insert(0, word);
        }
    }
    parts
}

/// Every part of the kit a sketch can name, with its words, in the order of the source.
/// The first has no name: it holds the words that stand alone.
pub fn parts() -> &'static [Part] {
    static PARTS: OnceLock<Vec<Part>> = OnceLock::new();
    PARTS.get_or_init(read)
}

pub fn part(name: &str) -> Option<&'static Part> {
    parts().iter().find(|part| part.name == name)
}

/// The library a part belongs to on the Libraries list, counted from zero. The words
/// that stand alone belong to "Time and printing".
pub fn library_of(owner: &str) -> Option<usize> {
    let word = if owner.is_empty() { "println!" } else { owner };
    KIT_LIBRARIES.iter().position(|library| library.word == word)
}

/// The words the card of a library shows: those of the part it is named for.
pub fn words_of(library: &KitLibrary) -> &'static [Word] {
    let name = if library.word == "println!" { "" } else { library.word };
    part(name).map(|part| part.words.as_slice()).unwrap_or_default()
}

/// The parts a library hands back that have words of their own: a `Dht` gives a
/// `Climate`, which holds a temperature and a humidity.
pub fn given_by(library: &KitLibrary) -> Vec<&'static Part> {
    let mut given: Vec<&'static Part> = Vec::new();
    for word in words_of(library) {
        let names: Vec<&str> = word
            .written
            .split(|letter: char| !letter.is_ascii_alphanumeric())
            .collect();
        for other in parts() {
            let is_a_library = KIT_LIBRARIES.iter().any(|library| library.word == other.name);
            if !other.name.is_empty()
                && !is_a_library
                && names.contains(&other.name.as_str())
                && !given.iter().any(|part| part.name == other.name)
            {
                given.push(other);
            }
        }
    }
    given
}

/// Every word of that name, whichever part it belongs to: `go_to` is a word of the LCD
/// and of the OLED screen.
pub fn named(name: &str) -> Vec<&'static Word> {
    parts()
        .iter()
        .flat_map(|part| part.words.iter())
        .filter(|word| word.name == name)
        .collect()
}

fn cell(text: &str) -> String {
    text.replace("\n\n", " ").replace('|', "\\|")
}

fn table(words: &[&Word]) -> String {
    let mut text = String::from("| Written | What it does |\n|---|---|\n");
    for word in words {
        text += &format!("| `{}` | {} |\n", word.written.replace('|', "\\|"), cell(&word.says));
    }
    text
}

fn indented(lines: &str) -> String {
    lines.lines().map(|line| format!("    {line}\n")).collect()
}

/// The guide to the libraries, as a page: `docs/LIBRARIES.md`.
pub fn as_document() -> String {
    let boards_with_kit: Vec<&boards::Board> =
        boards::all().iter().filter(|board| project::has_kit(board)).collect();
    let family = boards_with_kit.first().map(|board| board.family);
    let example_title = |id: &str| {
        family
            .and_then(|family| examples::find(family, id))
            .map(|example| example.title)
            .unwrap_or("")
    };
    let on_the_board = KIT_LIBRARIES.iter().filter(|l| l.group == KIT_BOARD_GROUP).count();
    let wired = KIT_LIBRARIES.len() - on_the_board;
    let mut text = String::new();
    text += "# The Liyab libraries\n\n";
    text += &format!("{}.\n\n", crate::announced());
    text += "This is the guide to the libraries that come with Liyab: what there is, how each part\nis wired, the few lines that use it, and every word a sketch can call.\n\n";
    text += "A program writes this page from the source of the libraries themselves\n(`liyab-check library-guide docs/LIBRARIES.md`), so it says what the code says. A test\nfails when the page and the source differ.\n\n";
    text += "In the application the same things are in three places:\n\n";
    text += "- the **Libraries** list at the left: a card for each library, with its lines, its\n  words and its example;\n";
    text += "- the shelf of lessons called **The Liyab libraries**, where Lia takes them one at a\n  time;\n";
    text += "- **Ask**, which answers a question that names a part or a word, as \"servo\" or\n  \"what does turn_to do\".\n\n";

    text += "## Contents\n\n";
    text += "1. What they are\n2. A sketch, line by line\n3. The libraries, one at a time\n4. Values the parts give back\n5. Pins by name\n6. When a part says nothing\n7. What the libraries do not do\n8. The lessons\n\n";

    text += "## 1. What they are\n\n";
    text += "Rust for a microcontroller usually begins with a page of setup that is different for\nevery chip. The Liyab libraries are short words for what a first program does: start the\nboard, switch its light, read its button, wait, print, and talk to common parts. One line\nat the top of a sketch brings all of them in, as an include does in the Arduino IDE:\n\n";
    text += &indented(KIT_LINE);
    text += "\n";
    text += &format!(
        "There are {} of them: {on_the_board} for the board itself and {wired} for parts you wire to it. The\nsame sketch builds for an ESP32, an RP2040 or an STM32, because what differs between the\nchips is inside the libraries and not in the sketch.\n\n",
        KIT_LIBRARIES.len()
    );
    text += "Nothing in them is hidden. They are a crate called `liyab` that Liyab writes into a\nfolder beside your sketch when it builds, so you can open it and read it. Each word is a\nfew lines over the chip's own library (esp-hal on an ESP32, embassy-rp on an RP2040). When\na program outgrows them, the libraries underneath are still there to use.\n\n";
    text += "And what you build with them is yours. The application may not be sold, but the libraries\nhave a license of their own, the MIT License, which is in that folder as `LICENSE`: a\nprogram made with them, and the examples and the programs of the lessons with it, may be\nused, shared and sold.\n\n";

    text += "## 2. A sketch, line by line\n\n";
    text += &indented("#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\n\n#[entry]\nfn main() -> ! {\n    let mut board = Board::start();\n    loop {\n        board.led.toggle();\n        wait_ms(500);\n    }\n}");
    text += "\n| Line | What it is for |\n|---|---|\n";
    for (line, why) in [
        ("#![no_std]", "There is no operating system on the chip, so the part of Rust that needs one is left out."),
        ("#![no_main]", "The program does not start the way a program on a computer does. `#[entry]` says where it starts."),
        ("use liyab::prelude::*;", "Brings in every word on this page."),
        ("#[entry]", "Marks the function the chip starts in."),
        ("fn main() -> !", "The `!` says that `main` never ends. A chip has nothing to go back to."),
        ("let mut board = Board::start();", "Starts the chip and hands over the board: its light, its button and its pins. Once, first thing."),
        ("loop { }", "What the chip does for as long as it has power."),
        ("board.led.toggle();", "A word of the library Light, asked of the light of the board."),
        ("wait_ms(500);", "A word that stands alone: wait half a second."),
    ] {
        text += &format!("| `{line}` | {why} |\n");
    }
    text += "\nHow a word is written tells you what it is:\n\n";
    text += "- `Servo::new(pin)` makes a part. It is written with the name of the part and two colons.\n";
    text += "- `servo.turn_to(90, 500)` is asked of a part that exists. It is written with the name\n  you gave the part, and a dot.\n";
    text += "- `reading.temperature` is a value a part holds. No brackets.\n";
    text += "- `wait_ms(500)` stands alone.\n\n";
    text += "In the tables below a word is shown with what goes in and what comes out, as the source\nhas it: `turn_to(degrees: u32, hold_ms: u32)` takes two whole numbers, and\n`distance_cm() -> Option<u32>` gives a whole number, or nothing when the part did not\nanswer. Section 6 says what to do with nothing.\n\n";

    text += "## 3. The libraries, one at a time\n";
    let mut group = "";
    for library in KIT_LIBRARIES {
        if library.group != group {
            group = library.group;
            text += &format!("\n### {group}\n");
        }
        text += &format!("\n#### {} (`{}`)\n\n", library.name, library.word);
        text += &format!("{}\n\n", library.blurb);
        text += &format!("- Wiring: {}.\n", library.wires);
        text += &format!(
            "- Example: **{}** (`{}`), in the Examples list.\n\n",
            example_title(library.example),
            library.example
        );
        let name = if library.word == "println!" { "" } else { library.word };
        if let Some(part) = part(name) {
            if !part.says.is_empty() {
                text += &format!("{}\n\n", part.says);
            }
        }
        text += &indented(library.sample);
        text += "\n";
        let words: Vec<&Word> = words_of(library).iter().collect();
        text += &table(&words);
        match library.word {
            "println!" => {
                text += "\n**Calculator keys.** Use the same `{}` for all four. Only the printed digits change.\n";
                text += &indented(concat!(
                    "let n = 42_u8;\n",
                    "println!(\"{} {} {} {}\", dec(n), hex(n), bin(n), oct(n));\n",
                    "// 42 2A 101010 52",
                ));
                text += "\n`dec(n)` is for printing. A reading in tenths has its own `reading.dec()` for math. ";
                text += "For example, `Tenths(234).dec()` gives `23.4` as an `f32`.\n";
                text += "\nThe helpers use Rust's number formats with no heap. For a signed negative number, ";
                text += "hex, bin and oct show its bits: `hex(-1_i8)` prints `FF`.\n";
            }
            "Analog" => {
                text += "\n`knob.kilo()` is a scale, not a voltage. A reading of `500` is halfway. ";
                text += "Use `knob.milVolts()` for the voltage itself. Each call takes a new reading.\n";
            }
            "Ina219" => {
                text += "\nA reading of `700` microamps is `0` whole milliamps. To keep small currents, ";
                text += "read `meter.microAmps()` directly. Do not multiply a rounded milliamp reading. ";
                text += "With a 0.1 ohm shunt the step is 100 microamps, not one. `None` means no reading.\n";
            }
            _ => {}
        }
        for given in given_by(library) {
            text += &format!("\nIt gives a `{}`: see section 4.\n", given.name);
        }
    }

    text += "\n## 4. Values the parts give back\n\n";
    text += "Some words give back more than a number. These are the values, with what each holds.\n";
    for part in parts() {
        let is_a_library = KIT_LIBRARIES.iter().any(|library| library.word == part.name);
        if part.name.is_empty() || is_a_library {
            continue;
        }
        text += &format!("\n#### `{}`\n\n{}\n\n", part.name, part.says);
        if part.prints {
            text += "It can be printed as it is, with `{}`.\n\n";
        }
        let words: Vec<&Word> = part.words.iter().collect();
        if !words.is_empty() {
            text += &table(&words);
        }
    }

    text += "\n## 5. Pins by name\n\n";
    text += "An example never says a pin number. It says `PIN_A`, `SDA` or `ANALOG`, and each board\nknows which of its pins that is. A part wired for one example is then wired for the next,\nand the same sketch fits another board. The Board tab in the application shows the same\nnames on a drawing of your board.\n\n";
    text += "| Board | LED | BUTTON |";
    let jobs: Vec<&str> = boards_with_kit
        .first()
        .and_then(|board| board.wires())
        .map(|wires| wires.list().iter().map(|(job, _)| *job).collect())
        .unwrap_or_default();
    for job in &jobs {
        text += &format!(" {job} |");
    }
    text += "\n|---|---|---|";
    text += &"---|".repeat(jobs.len());
    text += "\n";
    for board in &boards_with_kit {
        let Some(wires) = board.wires() else {
            continue;
        };
        let light = match board.led {
            Some(led) if led.on_board => led.pin.to_string(),
            Some(led) => format!("{}, an LED of your own", led.pin),
            None => "none".to_string(),
        };
        let button = match (board.button, board.family) {
            (Some(pin), _) => pin.to_string(),
            (None, boards::Family::Rp) => "BOOTSEL, not a pin".to_string(),
            (None, _) => "none".to_string(),
        };
        text += &format!("| {} | {light} | {button} |", board.name);
        for (_, pin) in wires.list() {
            text += &format!(" {pin} |");
        }
        text += "\n";
    }
    text += "\nOn a small board some names share a pin, and no example uses two names that share. A pin\nof your own choice is taken by its number: `board.pin(4)`, `board.output(4)`,\n`board.analog(26)`. On an STM32 a pin has a letter and a number, and is written that way:\n`board.output(PA5)`.\n\n";
    text += "A part takes the number itself as well. `Servo::new(PIN_A)` and\n`Servo::new(board.pin(PIN_A))` do the same, so use the one you find easier to read. The board\nhas to be started before the first part, with `Board::start()`, and one pin holds one part: the\nsecond part on the same pin stops the program and says which pin it is.\n\n";

    text += "## 6. When a part says nothing\n\n";
    text += "A word that reads a part gives `Option`: either `Some` with the reading in it, or `None`,\nwhich is nothing. Nothing means the part did not answer, or what it sent did not add up. A\nsketch says what to do in both cases:\n\n";
    text += &indented("match sensor.read() {\n    Some(reading) => println!(\"{}\", reading),\n    None => println!(\"the sensor does not answer\"),\n}");
    text += "\nWhen it is nothing every time, look in this order:\n\n";
    text += "1. Power. 3V3 to the part's VCC and GND to GND. A part with no power answers nothing.\n";
    text += "2. The two wires of the bus, for a part on SDA and SCL. They are easy to swap.\n";
    text += "3. Whether the part is there at all. The example **Which parts are on the bus**\n   (`kit-i2c-scan`) asks every address and prints the ones that answer.\n";
    text += "4. The address. A part that answers at another address than the usual one is made with\n   `at`, as `Lcd::at(&bus, 0x3F)`.\n";
    text += "5. The voltage. A pin of these boards takes 3.3 V. The notes in section 3 say which parts\n   give 5 V and what to put in between.\n\n";
    text += "The bus itself says what went wrong, in one of these words:\n\n";
    if let Some(errors) = part("I2cError") {
        let words: Vec<&Word> = errors.words.iter().collect();
        text += &table(&words);
    }

    text += "\n## 7. What the libraries do not do\n\n";
    text += "They are for a first program and for the common parts. They do not do Wi-Fi, Bluetooth,\ninterrupts or tasks that run side by side. For those, the lessons go on to the chip's own\nlibraries, and the Libraries list has the crates from crates.io beside these. A sketch may\nuse both: the line at the top does not take anything away.\n\n";
    text += "A typed line reaches a sketch over the cable that carries what it prints. An RP2040 hears\nit over its own USB, and so do the ESP32-C3, the ESP32-C6 and the ESP32-S3 over theirs. An\nESP32 DevKit V1 hears through the serial adapter on the board, and an STM32 on pin A10, from\nthe TX of a USB-to-serial adapter. Two boards do not hear yet: the ESP32-S2 Mini, and an\nESP32-C3-DevKitM-1 through its socket, which is a serial adapter and not the USB of the\nchip. On an ESP32-C6 or ESP32-S3 DevKitC, use the socket marked USB. It was run on a real\nRP2040-Zero and on a real ESP32-C3 Super Mini. On the other boards it builds, and was\nnot run.\n\n";
    text += "The simulator in the Debug tab knows the light, the button, waiting and printing. It does\nnot know the parts you wire, or what you type. Verify builds the whole sketch, and a board\nruns it.\n\n";

    text += "## 8. The lessons\n\n";
    text += "The shelf **The Liyab libraries** in the Lessons list, in order:\n\n";
    text += "| Lesson | Minutes | What it is about |\n|---|---|---|\n";
    for lesson in lessons::on_shelf("libraries") {
        text += &format!("| {} | {} | {} |\n", cell(&lesson.title), lesson.minutes, cell(&lesson.about));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(owner: &str, name: &str) -> String {
        named(name)
            .into_iter()
            .find(|word| word.owner == owner)
            .unwrap_or_else(|| panic!("{owner} has no word {name}"))
            .written
            .clone()
    }

    #[test]
    fn every_word_of_the_kit_says_what_it_does() {
        let mut words = 0;
        for part in parts() {
            if !part.name.is_empty() {
                assert!(!part.says.is_empty(), "{} says nothing of itself", part.name);
            }
            for word in &part.words {
                assert!(!word.says.is_empty(), "{} says nothing: write a sentence over it in the kit", word.written);
                assert!(word.says.ends_with('.'), "{}: {}", word.written, word.says);
                words += 1;
            }
        }
        assert!(words >= 150, "only {words} words were read from the kit");
    }

    #[test]
    fn a_word_is_shown_as_a_sketch_writes_it() {
        // A part takes a pin or its number, and is shown with the pin.
        assert_eq!(written("Servo", "new"), "Servo::new(pin: Pin) -> Servo");
        assert_eq!(written("Stepper", "new"), "Stepper::new(coils: [Pin; 4]) -> Stepper");
        assert_eq!(written("ShiftRegister", "new"), "ShiftRegister::new(data: Pin, clock: Pin, latch: Pin) -> ShiftRegister");
        assert!(part("PinOrNumber").is_none() && named("taken").is_empty());
        assert_eq!(written("Servo", "turn_to"), "servo.turn_to(degrees: u32, hold_ms: u32)");
        assert_eq!(written("Bh1750", "new"), "Bh1750::new(bus: &I2c) -> Bh1750");
        assert_eq!(written("Lcd", "new"), "Lcd::new(bus: &I2c) -> Option<Lcd>");
        assert_eq!(written("Ultrasonic", "distance_cm"), "ultrasonic.distance_cm() -> Option<u32>");
        // A word that stands alone and is a library's own is on the card of that library.
        assert_eq!(written("Line", "heard"), "heard() -> Option<Line>");
        assert_eq!(written("Line", "number_after"), "line.number_after(word: &str) -> Option<i32>");
        assert!(part("").unwrap().words.iter().all(|word| word.name != "heard"));
        assert_eq!(written("ShiftRegister", "write"), "shift_register.write(byte: u8)");
        assert_eq!(written("I2c", "is_there"), "bus.is_there(address: u8) -> bool");
        assert_eq!(written("Board", "led"), "board.led: Light");
        assert_eq!(written("Climate", "temperature"), "reading.temperature: Tenths");
        assert_eq!(written("I2cError", "NoAnswer"), "I2cError::NoAnswer");
        assert_eq!(written("", "wait_ms"), "wait_ms(milliseconds: u32)");
        assert_eq!(written("", "milsec"), "milsec() -> u64");
        assert_eq!(written("", "microsec"), "microsec() -> u64");
        assert_eq!(written("Analog", "kilo"), "knob.kilo() -> u32");
        assert_eq!(written("Tenths", "dec"), "value.dec() -> f32");
        assert_eq!(written("Ina219", "microAmps"), "meter.microAmps() -> Option<i32>");
        assert_eq!(written("Ads1115", "milVolts"), "converter.milVolts(input: u8) -> Option<i32>");
        for word in ["dec", "hex", "bin", "oct"] {
            assert!(written("", word).ends_with(" -> impl Display"));
        }
        // The old spellings still build, but do not clutter cards and suggestions.
        for (owner, word) in [
            ("", "millis"), ("", "micros"), ("", "micsec"),
            ("Light", "colour"), ("Light", "has_colour"),
            ("Analog", "per_mille"), ("Analog", "per_thousand"), ("Analog", "millivolts"),
            ("Tenths", "as_decimal"), ("Tenths", "as_f32"),
            ("Ina219", "milliamps"), ("Ina219", "milliamperes"),
            ("Ina219", "millivolts"), ("Ads1115", "millivolts"),
        ] {
            assert!(part(owner).unwrap().words.iter().all(|one| one.name != word), "{word}");
        }
        assert_eq!(written("", "println!"), "println!(\"words and {}\", value)");
        // What the kit keeps to itself is not a word of a sketch.
        assert!(named("_print").is_empty());
        assert!(part("Lines").is_none());
        assert!(part("Climate").unwrap().prints && part("Tenths").unwrap().prints);
    }

    #[test]
    fn every_library_on_the_list_has_words_and_knows_what_it_gives() {
        for (index, library) in KIT_LIBRARIES.iter().enumerate() {
            let words = words_of(library);
            assert!(!words.is_empty(), "{} has no words", library.name);
            if library.group != KIT_BOARD_GROUP {
                assert!(
                    words.iter().any(|word| word.kind == Kind::Makes),
                    "{} cannot be made",
                    library.name
                );
            }
            let owner = if library.word == "println!" { "" } else { library.word };
            assert_eq!(library_of(owner), Some(index), "{}", library.name);
        }
        let dht = KIT_LIBRARIES.iter().find(|library| library.word == "Dht").unwrap();
        let given: Vec<&str> = given_by(dht).iter().map(|part| part.name.as_str()).collect();
        assert_eq!(given, ["Climate"]);
        assert_eq!(named("go_to").len(), 2, "the LCD and the OLED screen both have it");
    }

    #[test]
    fn the_guide_is_whole_and_in_plain_text() {
        let guide = as_document();
        for library in KIT_LIBRARIES {
            assert!(guide.contains(&format!("#### {} (`{}`)", library.name, library.word)));
            assert!(guide.contains(library.example), "{}", library.example);
        }
        for dash in ['\u{2014}', '\u{2013}'] {
            assert!(!guide.contains(dash), "a long dash in the guide");
        }
        assert!(guide.contains("| `servo.turn_to(degrees: u32, hold_ms: u32)` |"));
        assert!(guide.contains("| Waveshare RP2040-Zero |"), "the table of pins has no RP2040-Zero");
        assert!(guide.contains("One line at the top"), "the lessons are not listed");
        // An example that the guide names is one that exists, with a title.
        assert!(!guide.contains("Example: **** ("));
    }

    #[test]
    fn the_guide_on_disk_is_the_one_the_source_gives() {
        let page = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/LIBRARIES.md");
        let on_disk = std::fs::read_to_string(&page).unwrap_or_default().replace("\r\n", "\n");
        assert!(
            on_disk == as_document(),
            "docs/LIBRARIES.md is not what the kit says now. Write it again: liyab-check library-guide docs\\LIBRARIES.md"
        );
    }
}
