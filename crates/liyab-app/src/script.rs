//! Working Liyab without a person: a list of commands, one a line, that does what a user
//! would do and keeps pictures of the result.
//!
//! This is how a change to the window is checked before it is called done: a script opens
//! a lesson, presses Verify, waits for the build and saves a picture, and somebody looks at
//! the picture. `liyab --script FILE`, or `liyab --do "lesson your-first-light; shot a.png"`.
//!
//! ```text
//! wait SECONDS            let time pass
//! board ID                choose a board
//! example ID              open an example
//! lesson ID               open a lesson
//! step N                  go to a step of the lesson, counted from one
//! next | back             one step on, one step back
//! answer N                pick a choice of the question, counted from one
//! rail NAME               lessons | examples | libraries | sketches | boards | tools | none
//! tab NAME                output | problems | serial | debug
//! side NAME               lia | ask | board
//! focus | dock            toggle the side panels or output drawer
//! fullscreen              what F11 does. In a run worked by a script only what the window
//!                         says about itself changes: the window keeps the size it was given
//! opening SECONDS         the opening, held at that moment of it for a picture. A
//!                         moment past its end puts it away
//! closing SECONDS         the closing, held at that moment of it for a picture
//! tuck SHARE              the window being put away, held that far along: 0 to 1
//! zoom HOW                the size of the editor's text: in | out | reset | fit, or a
//!                         number of hundredths such as 150
//! drag WHICH POINTS       the border of list | lia | output dragged to that size. Nought
//!                         puts it back where Liyab lays it out
//! view NAME               change the studio window by its short name
//! story NAME              play one of the twelve idle stories
//! expect scene TEXT       read the current room, motion, pose and tick
//! pose NAME               Lia does one of her poses, by its name: Bye, Trophy, Hush
//! filter TEXT             search the lesson list; use an empty filter to clear
//! ask QUESTION            ask Lia, as the box of Ask does
//! think SECONDS           how long she thinks before the answers that follow. In a run
//!                         worked by a script she answers at once unless this says so
//! library NAME            a crate of the shelf: add it to the open sketch, or take it
//!                         out. A Liyab library, by its word (Servo, Dht): open its card.
//!                         liyab | crates | in use: show that part of the list
//! peek WORD | peek close   look inside a word of the sketch where it first stands, as
//!                         Alt+F12 does, and put the panel away again
//! definition WORD         go to where a word is written, as F12 does
//! go-back                 back to where the cursor was before that, as Alt+Left does
//! point-lia ITEM          move to view, spark, camera, lamp, borrow or report in the Lia panel, or
//!                         to choice or none under an answer that asks which note is meant, or to
//!                         lesson, the first lesson that speaks of what was asked
//! point WORD | point away the pointer of the mouse put on a word of the sketch, where it
//!                         first stands from the line of the cursor on, and taken away.
//!                         The window takes it as it takes the mouse itself
//! click [ctrl | right]    a click where the pointer is: plain, with Ctrl held as for
//!                         going to where a word is written, or with the right button
//!                         for the menu of the word
//! debug | advance N       start or step through the teaching simulator
//! over | out              step over a function that is called, and run to the end of the
//!                         one the simulator is in, as F8 and Shift+F8 do
//! boot                    change the simulated button state
//! intro | gesture         preview the opening or the heart gesture
//! camera                  the close view of Lia's workbench, and back
//! turn N                  pull Lia sideways as a drag does. N is 0 to 24: up to 9 she
//!                         looks left, from 15 she looks right, between them she faces front
//! landing-preview         show a labeled animation, never start an upload
//! verify                  press Verify
//! get-ready               press Get ready in Tools: it installs what the board still
//!                         needs into Liyab's home, from the internet
//! wait-ready              wait until Get ready is over
//! wait-build              wait until the build is over, and the upload after it if
//!                         there is one
//! wait-format             wait for rustfmt and the editor, then check the result with expect
//! port NAME               choose a port, as a click on its row in the list does
//! upload                  press Upload. Only in a run that may: see below
//! monitor | monitor off   open the serial monitor on the chosen port, or close it.
//!                         Opening only in a run that may: see below
//! send TEXT               type a line in the box of the serial monitor and send it to
//!                         the board, as the Send button does. Only while the monitor
//!                         is open: without it the run ends there, with exit code 3
//! copy-output             press the button that copies the whole of the Output tab
//! serial hold | go | times | scale | clear | save PATH
//!                         the small buttons of the serial monitor: hold the lines still and
//!                         let them go on, show the times they came at or not, give each name
//!                         of the plotter its own scale or not, clear it all, and write it into
//!                         a file (`.csv`: the numbers as a table)
//! replace OLD => NEW      change text in the editor. `\n` in NEW is the end of a line
//! type TEXT               type it at the end of the program, a key at a time
//! type-here TEXT          type it where the cursor is, at once. The editor then offers
//!                         the words that can be written there, as it does to a hand
//! offer                   ask for those words where nothing was typed, as Ctrl+Space does
//! offer-take [NAME]       put one of them into the sketch: the chosen one, as Tab
//!                         does, or the one that is named
//! goto LINE               put the cursor on a line
//! file                    press File at the top: its menu opens, and at the next
//!                         `file` it is put away again
//! menu NAME [LIST]        open a menu at the top: file | edit | sketch | tools | help,
//!                         with the list beside one of its lines when that is named:
//!                         `menu tools board`, `menu tools port`, `menu file sketchbook`.
//!                         `menu none` puts every menu away
//! do NAME                 do what a line of a menu does, by its name: format, comment,
//!                         go-to-line, rename, archive, board-info and the rest
//!                         (`menus.rs` has the list). Also replace-one, replace-all and
//!                         find-close, which are buttons of the bar that finds
//! find TEXT               open the bar that finds, with that text in it
//! find-how HOW            how it looks: `plain`, or `case`, `word` or both
//! replace-with TEXT       what the bar writes in the place of what it finds. Alone, it
//!                         writes nothing there
//! select WHAT             select in the editor: `all`, `none`, `line N`, `lines A B`,
//!                         or a word of the sketch, where it first stands
//! box TEXT                type into the small window that is open: the one that asks
//!                         for a line, for another name, or for a part of the sketch
//! box-enter | box-close   press Enter in it, and put it away
//! box-other               press its second button: `Do not save`, in the window that
//!                         asks what becomes of changes that are not saved
//! ask-to-save             from here on, the run is asked what becomes of such changes
//!                         before another program takes the editor, as a person is.
//!                         Without it a script goes on, and the changes are kept
//! sketch DO NAME          a sketch of the sketchbook, by its name: `open`, `rename`
//!                         and `delete` (each of the two opens its small window, as the
//!                         menu of the right button does), `duplicate`, and `menu`, which
//!                         opens that menu on its row in the Sketches list
//! data DO NAME            a file beside the sketch: `make` and `open` it, `put-in` the line
//!                         that takes it into the sketch, `rename OLD > NEW` and `delete`
//!                         it, `ask-rename` and `ask-delete` for the small windows the
//!                         right button opens. `data type TEXT` types at the end of the
//!                         one in front, and `data sketch` puts the sketch back in front
//! break LINE              mark a line for the simulator to stop at, or take the mark
//!                         off, as a click beside its number does
//! run-to LINE             run the simulator on until the program comes to a line
//! group NAME              open a group of the Examples list, or shut it
//! new-sketch [AS]         a new sketch, as File, New sketch does. It is the bare
//!                         `frame`, or starts as `blink` or `hello` when that is said
//! open-file PATH          open a sketch from anywhere, as File, Open does once a file
//!                         is chosen in the window of Windows
//! save                    save what is in the editor, as Ctrl+S does
//! save-as PATH            save it under that name and in that place, as File, Save as
//!                         does once a place is chosen. A file that is there is
//!                         written over
//! choose open | save      show the window of Windows that chooses a file, as File,
//!                         Open and File, Save as do. Only in a run that may: see below
//! hear TEXT               a line as if a board had sent it, for the serial monitor
//! leave                   leave the lesson that is open
//! expect WHERE TEXT       WHERE has to say TEXT, or the run ends there with exit code 3.
//!                         WHERE is bar | lia | card | output | editor | ask | ask.box |
//!                         debug | zoom | window | light | port | serial | file | menu |
//!                         find | box | selection | copied | stops | sketches | archive |
//!                         offer (the words the editor offers at the cursor) | data (the
//!                         files beside the sketch and the one in front) | marks (what is
//!                         underlined in the editor: `error on line 11, columns 26 to 51`).
//!                         `menu` is the menu that is open and every line of it, `find`
//!                         the bar that finds, `box` the small window that asks for one
//!                         thing, `selection` what is selected in the editor, `copied`
//!                         what a script cut or copied, `stops` the lines the simulator
//!                         stops at, `sketches` the names in the sketchbook, and
//!                         `archive` the file the sketch was last packed into. `light` is the
//!                         part a lesson lights, and whether the window has drawn it:
//!                         `verify, on the screen`. `serial` is what the monitor has
//!                         heard. `card` is the card about the last failure, which stands
//!                         where Lia's words stood: `lia` does not read it. `ask.box` is
//!                         the box of Ask, `box: empty` when nothing is typed in it, and
//!                         the question the answer is to. `peek` is the panel that looks
//!                         inside a word: the word, what it is and where, and its lines.
//!                         `caret` is the line the cursor is on: `line 12`. `pointer`
//!                         is what the pointer of the mouse is told of the word it
//!                         rests on, and the word whose menu is open. `file` is the
//!                         file in the editor, where it is kept, whether it was
//!                         changed, and the list of recent files
//! shot FILE.png           save a picture of the window. Nothing else is done until the
//!                         picture is taken; one that does not come ends the run, code 3
//! grow N                  make the program N times as long, to measure the editor
//! cost LABEL              write down how long a frame took since the last time
//! quit                    close
//! ```
//!
//! A script does not write to a board or open a port by itself. `upload` and `monitor` are
//! refused, and the run ends with exit code 3, unless whoever started the run named the
//! port that is chosen in the environment: `LIYAB_SCRIPT_MAY_USE=COM9`. The scripts of
//! `tools/scripts` are never run with it. A run on a real board is started by a tool of
//! `tools/hardware`, which first makes sure which board is on the port.
//!
//! Nor does a script show a window of Windows. `choose` is refused in the same way unless
//! the run was started with `LIYAB_SCRIPT_MAY_SHOW=files`: that window stands in front of
//! whoever uses the computer until it is answered. `tools/files-window.ps1` starts such a
//! run and answers the window itself.

use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Wait(f32),
    Board(String),
    Example(String),
    Lesson(String),
    Step(usize),
    Next,
    Back,
    Answer(usize),
    Rail(String),
    Tab(String),
    Side(String),
    Focus,
    Fullscreen,
    Closing(f32),
    Tuck(f32),
    Zoom(String),
    Drag(String, f32),
    Pose(String),
    Dock,
    Filter(String),
    Ask(String),
    /// How long Lia thinks before the answers that follow, in seconds.
    Think(f32),
    /// Looks inside a word of the sketch where it first stands, as Alt+F12 does.
    Peek(String),
    /// Goes to where a word is written, as F12 does: in the sketch, or looks inside it.
    Definition(String),
    /// Puts the panel away, as Esc does.
    PeekClose,
    /// Goes back to where the cursor was, as Alt and the left arrow does.
    GoBack,
    /// Puts the pointer of the mouse on a word of the sketch, or takes it away.
    Point(String),
    PointLia(&'static str),
    /// A click where the pointer is: plain, with Ctrl held, or with the right button.
    Click(String),
    /// Presses Play in the simulator, or pauses it, as F5 does.
    Play,
    /// Steps over a function in the simulator, as F8 does.
    Over,
    /// Runs to the end of the function the simulator is in, as Shift+F8 does.
    Out,
    Library(String),
    Debug,
    Advance(usize),
    Boot,
    Intro,
    Opening(f32),
    LandingPreview,
    Gesture,
    Camera,
    View(liyab_mascot::atelier::Place),
    Story(liyab_mascot::atelier::Moment),
    Turn(usize),
    Verify,
    WaitBuild,
    GetReady,
    WaitReady,
    WaitFormat,
    Replace(String, String),
    Type(String),
    Goto(usize),
    /// Presses File at the top: its menu opens, or is put away again.
    FileMenu,
    /// Opens a menu at the top by its name, with the list beside one of its lines when
    /// that is named too. `none` puts every menu away.
    Menu(String),
    /// Does what a line of a menu does, by its name.
    Do(String),
    /// Opens the bar that finds, with a text in it.
    Find(String),
    /// How the bar looks for it: `case`, `word`, both, or `plain`.
    FindHow(String),
    /// What the bar writes in the place of what it finds.
    ReplaceWith(String),
    /// Selects in the editor: all, none, lines, or a word.
    Select(String),
    /// Types into the small window that is open.
    Box(String),
    /// Presses Enter in the small window that is open.
    BoxEnter,
    /// Puts it away.
    BoxClose,
    /// Presses its second button: `Do not save`.
    BoxOther,
    /// From here on the run is asked what becomes of changes that are not saved.
    AskToSave,
    /// Types a text where the cursor is, as keys do, and offers words for it.
    TypeHere(String),
    /// Asks for the words that can be written at the cursor, as Ctrl+Space does.
    Offer,
    /// Puts a word of the list at the cursor into the sketch: the chosen one, or the
    /// one that is named.
    OfferTake(String),
    /// A sketch of the sketchbook: what is done with it, and its name.
    Sketch(String, String),
    /// A file beside the sketch: what is done with it, and its name or the text.
    Data(String, String),
    /// Marks a line for the simulator to stop at, or takes the mark off.
    Break(usize),
    /// Marks a line for the simulator to stop at, and leaves a line that is marked as
    /// it is: a step of a lesson that is shown twice does not take its own mark off.
    BreakAt(usize),
    /// Runs the simulator on until the program comes to a line.
    RunTo(usize),
    /// Opens a group of the Examples list, or shuts it.
    Group(String),
    /// A new sketch, as File, New sketch does.
    NewSketch,
    /// A new sketch that starts as a program and not as the bare frame.
    NewAs(String),
    /// Opens a sketch from anywhere, as File, Open does once a file is chosen.
    OpenFile(PathBuf),
    /// Saves what is in the editor, as Ctrl+S does.
    Save,
    /// Saves it under a name and in a place, as File, Save as does once one is chosen.
    SaveAs(PathBuf),
    /// Shows the window of Windows that chooses a file: `open` or `save`. Refused
    /// unless the run was started with `LIYAB_SCRIPT_MAY_SHOW=files`.
    Choose(String),
    Hear(String),
    /// Locks a port by its name, or takes its lock off.
    Lock(String),
    /// Opens the list of ports at the top, as a click on Port does.
    Ports,
    /// Chooses a port by its name, as a click on its row does.
    Port(String),
    /// Presses Upload: builds, and puts the program on the board. Refused unless the run
    /// was started with the port named in `LIYAB_SCRIPT_MAY_USE`.
    Upload,
    /// Opens the serial monitor on the port that is chosen, or closes it. Opening is
    /// refused as `Upload` is.
    Monitor(bool),
    /// Presses one of the small buttons of the serial monitor: `hold`, `go`, `times`, `scale`,
    /// `clear`, or `save` with a path.
    Serial(String),
    /// Copies the whole of the Output tab.
    CopyOutput,
    Send(String),
    Leave,
    Expect(String, String),
    Shot(PathBuf),
    Grow(usize),
    Cost(String),
    Quit,
}

/// What a script can hold to its word, by the name it gives after `expect`.
pub const PLACES: &[&str] = &[
    "bar", "lia", "card", "output", "editor", "ask", "ask.box", "chats", "peek", "pointer", "caret", "debug", "zoom",
    "window", "light", "port", "serial", "file", "menu", "find", "box", "selection", "copied", "stops",
    "sketches", "archive", "offer", "lesson", "scene", "data", "marks",
];

/// Whether a script may open a port or send a program to it: only when whoever started
/// the run named exactly that port. `named` is what `LIYAB_SCRIPT_MAY_USE` holds.
pub fn may_use(port: &str, named: Option<&str>) -> bool {
    !port.is_empty() && named.is_some_and(|named| named.eq_ignore_ascii_case(port))
}

/// Reads one command. An empty line or one that starts with `#` is no command.
pub fn parse_line(line: &str) -> Result<Option<Command>, String> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(None);
    }
    let (word, rest) = line
        .split_once(char::is_whitespace)
        .map(|(word, rest)| (word, rest.trim()))
        .unwrap_or((line, ""));
    let needs = |what: &str| -> Result<String, String> {
        if rest.is_empty() {
            Err(format!("`{word}` needs {what}"))
        } else {
            Ok(rest.to_string())
        }
    };
    let number = |what: &str| -> Result<usize, String> {
        needs(what)?
            .parse::<usize>()
            .map_err(|_| format!("`{word} {rest}`: {what} is a whole number"))
    };
    Ok(Some(match word {
        "wait" => Command::Wait(
            needs("a number of seconds")?
                .parse::<f32>()
                .map_err(|_| format!("`wait {rest}`: not a number of seconds"))?,
        ),
        "board" => Command::Board(needs("the id of a board")?),
        "example" => Command::Example(needs("the id of an example")?),
        "lesson" => Command::Lesson(needs("the id of a lesson")?),
        "step" => Command::Step(number("the step")?),
        "next" => Command::Next,
        "back" => Command::Back,
        "answer" => Command::Answer(number("the choice")?),
        "rail" => Command::Rail(needs("the name of a list")?),
        "tab" => Command::Tab(needs("the name of a tab")?),
        "side" => Command::Side(needs("lia, ask or board")?),
        "focus" => Command::Focus,
        "fullscreen" => Command::Fullscreen,
        "closing" => Command::Closing(
            needs("a moment in seconds")?
                .parse::<f32>()
                .map_err(|_| format!("`closing {rest}`: not a number of seconds"))?,
        ),
        "tuck" => Command::Tuck(
            needs("how far along, 0 to 1")?
                .parse::<f32>()
                .map_err(|_| format!("`tuck {rest}`: not a number from 0 to 1"))?,
        ),
        "zoom" => Command::Zoom(needs("in, out, reset, fit or a number of hundredths")?),
        "drag" => {
            let (which, size) = rest
                .split_once(char::is_whitespace)
                .ok_or("`drag` is written as: drag list|lia|output POINTS")?;
            let size = size
                .trim()
                .parse::<f32>()
                .map_err(|_| format!("`drag {rest}`: the size is a number of points"))?;
            Command::Drag(which.to_string(), size)
        }
        "pose" => Command::Pose(needs("the name of a pose")?),
        "dock" => Command::Dock,
        "filter" => Command::Filter(rest.to_owned()),
        "ask" => Command::Ask(needs("a question")?),
        "peek" => match rest {
            "" => return Err("`peek` needs a word of the sketch, or `peek close`".to_string()),
            "close" => Command::PeekClose,
            word => Command::Peek(word.to_string()),
        },
        "definition" => Command::Definition(needs("a word of the sketch")?),
        "go-back" => Command::GoBack,
        "point-lia" => Command::PointLia(match rest {
            "view" => "lia.view",
            "spark" => "lia.spark",
            "camera" => "lia.camera",
            "lamp" => "lia.lamp",
            "borrow" => "lia.borrow",
            "report" => "lia.report",
            "choice" => "lia.choice",
            "none" => "lia.none",
            "lesson" => "lia.lesson",
            _ => return Err("point-lia expects view, spark, camera, lamp, borrow, report, choice, none or lesson".into()),
        }),
        "point" => Command::Point(needs("a word of the sketch, or `away`")?),
        "click" => match rest {
            "" | "ctrl" | "right" => Command::Click(rest.to_string()),
            other => return Err(format!("`click` is a click, `click ctrl` or `click right`, not `click {other}`")),
        },
        "play" => Command::Play,
        "over" => Command::Over,
        "out" => Command::Out,
        "think" => Command::Think(
            needs("a number of seconds")?
                .parse::<f32>()
                .map_err(|_| format!("`think {rest}`: not a number of seconds"))?,
        ),
        "library" => Command::Library(needs("a library name")?),
        "debug" => Command::Debug,
        "advance" => Command::Advance(number("number of steps")?),
        "boot" => Command::Boot,
        "intro" => Command::Intro,
        "opening" => Command::Opening(
            needs("a moment in seconds")?
                .parse::<f32>()
                .map_err(|_| format!("`opening {rest}`: not a number of seconds"))?,
        ),
        "gesture" => Command::Gesture,
        "camera" => Command::Camera,
        "view" => Command::View(liyab_mascot::atelier::Place::ALL.into_iter()
            .find(|place| format!("{place:?}").eq_ignore_ascii_case(rest))
            .ok_or_else(|| format!("Unknown view: {rest}"))?),
        "story" => Command::Story(liyab_mascot::atelier::Moment::STORIES.into_iter()
            .find(|story| format!("{story:?}").eq_ignore_ascii_case(rest))
            .ok_or_else(|| format!("Unknown story: {rest}"))?),
        "turn" => Command::Turn(number("turn stop, 0 to 24")?),
        "landing-preview" => Command::LandingPreview,
        "verify" => Command::Verify,
        "wait-build" => Command::WaitBuild,
        "get-ready" => Command::GetReady,
        "wait-ready" => Command::WaitReady,
        "wait-format" => Command::WaitFormat,
        "replace" => {
            let (old, new) = rest
                .split_once("=>")
                .ok_or("`replace` is written as: replace OLD => NEW")?;
            Command::Replace(old.trim().to_string(), new.trim().to_string())
        }
        "type" => Command::Type(needs("the text to type")?),
        "goto" => Command::Goto(number("the line")?),
        "file" => Command::FileMenu,
        "menu" => Command::Menu(needs("the name of a menu, or `none`")?),
        "do" => Command::Do(needs("the name of a line of a menu")?),
        "find" => Command::Find(needs("the text to find")?),
        "find-how" => match rest {
            "plain" | "case" | "word" | "case word" | "word case" => Command::FindHow(rest.to_string()),
            other => return Err(format!("`find-how` is plain, case, word or `case word`, not `{other}`")),
        },
        "replace-with" => Command::ReplaceWith(rest.to_string()),
        "select" => Command::Select(needs("all, none, `line N`, `lines A B`, `end N` or a word of the sketch")?),
        "box" => Command::Box(rest.to_string()),
        "box-enter" => Command::BoxEnter,
        "box-close" => Command::BoxClose,
        "box-other" => Command::BoxOther,
        "ask-to-save" => Command::AskToSave,
        "type-here" => Command::TypeHere(needs("the text to type at the cursor")?),
        "offer" => Command::Offer,
        "offer-take" => Command::OfferTake(rest.to_string()),
        "sketch" => {
            let (what, name) = rest
                .split_once(char::is_whitespace)
                .ok_or("`sketch` is written as: sketch open|rename|duplicate|delete|menu NAME")?;
            if !["open", "rename", "duplicate", "delete", "menu"].contains(&what) {
                return Err(format!("`sketch {what}`: a sketch is opened, renamed, duplicated or deleted, or its menu is opened"));
            }
            Command::Sketch(what.to_string(), name.trim().to_string())
        }
        "data" => {
            let (what, name) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
            let wants_more =
                ["open", "make", "type", "put-in", "rename", "delete", "ask-rename", "ask-delete"].contains(&what);
            let has_both = what != "rename" || name.contains('>');
            if !wants_more && what != "sketch" || wants_more && name.trim().is_empty() || !has_both {
                return Err(
                    "`data` is written as: data open|make|put-in|delete|ask-rename|ask-delete NAME, \
                     data rename OLD > NEW, data type TEXT, or data sketch"
                        .to_string(),
                );
            }
            Command::Data(what.to_string(), name.to_string())
        }
        "break" => Command::Break(number("the line")?),
        "break-at" => Command::BreakAt(number("the line")?),
        "run-to" => Command::RunTo(number("the line")?),
        "group" => Command::Group(needs("the name of a group of examples")?),
        "new-sketch" if !rest.is_empty() => match rest {
            "blink" | "hello" | "frame" => Command::NewAs(rest.to_string()),
            other => return Err(format!("a new sketch starts as frame, blink or hello, not as `{other}`")),
        },
        "new-sketch" => Command::NewSketch,
        "open-file" => Command::OpenFile(PathBuf::from(needs("the path of a sketch")?)),
        "save" => Command::Save,
        "save-as" => Command::SaveAs(PathBuf::from(needs("the path to save the sketch under")?)),
        "choose" => match rest {
            "open" | "save" => Command::Choose(rest.to_string()),
            other => return Err(format!("`choose` is `choose open` or `choose save`, not `choose {other}`")),
        },
        "hear" => Command::Hear(needs("the text of a line")?),
        "lock" => Command::Lock(needs("the name of a port")?),
        "ports" => Command::Ports,
        "port" => Command::Port(needs("the name of a port")?),
        "upload" => Command::Upload,
        "monitor" => match rest.trim() {
            "" | "on" => Command::Monitor(true),
            "off" => Command::Monitor(false),
            other => return Err(format!("`monitor` opens the serial monitor and `monitor off` closes it, not `monitor {other}`")),
        },
        "copy-output" => Command::CopyOutput,
        "serial" => match rest.trim() {
            what @ ("hold" | "go" | "times" | "times off" | "scale" | "scale off" | "clear") => Command::Serial(what.to_string()),
            what if what.strip_prefix("save ").is_some_and(|path| !path.trim().is_empty()) => Command::Serial(what.to_string()),
            other => return Err(format!("`serial` is one of hold, go, times, scale, clear and `save PATH`, not `serial {other}`")),
        },
        "send" => Command::Send(needs("the line to send to the board")?),
        "leave" => Command::Leave,
        "expect" => {
            let (place, text) = rest
                .split_once(char::is_whitespace)
                .ok_or("`expect` is written as: expect WHERE TEXT")?;
            if !PLACES.contains(&place) {
                return Err(format!(
                    "`expect {place}`: the place is one of {}",
                    PLACES.join(", ")
                ));
            }
            Command::Expect(place.to_string(), text.trim().to_string())
        }
        "shot" => Command::Shot(PathBuf::from(needs("the name of a picture file")?)),
        "grow" => Command::Grow(number("how many times as long")?),
        "cost" => Command::Cost(needs("a name for the measurement")?),
        "quit" => Command::Quit,
        other => return Err(format!("`{other}` is not a command of a script")),
    }))
}

/// Reads a script: one command a line, or several on a line with `;` between them.
pub fn parse(text: &str) -> Result<Vec<Command>, String> {
    let mut commands = Vec::new();
    // Notepad and the older PowerShell put a mark at the very start of a file they save.
    // It is no part of the first command.
    for line in text.trim_start_matches('\u{feff}').lines() {
        // A line of remarks is no command, whatever stands in it. One with a `;` in it
        // used to be cut there, and what came after was read as a command (found on 21
        // December 2026, by a script whose remark had one).
        if line.trim_start().starts_with('#') {
            continue;
        }
        // A line that carries text may have a `;` in the text, so it is not cut.
        let carries_text = ["replace", "hear", "expect", "ask ", "type", "find ", "box "]
            .iter()
            .any(|word| line.trim_start().starts_with(word));
        let parts: Vec<&str> = if carries_text {
            vec![line]
        } else {
            line.split(';').collect()
        };
        for part in parts {
            if let Some(command) = parse_line(part)? {
                commands.push(command);
            }
        }
    }
    Ok(commands)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_remark_with_a_semicolon_in_it_is_still_a_remark() {
        assert_eq!(
            parse("# first the lesson; then the picture\n  # and this; too\nquit\n").unwrap(),
            vec![Command::Quit]
        );
        // After a command and its `;` a remark may follow, as it always could.
        assert_eq!(parse("quit; # done").unwrap(), vec![Command::Quit]);
    }

    #[test]
    fn a_script_is_read_a_line_at_a_time() {
        let script = "# opens the first lesson\nlesson your-first-light\nstep 3; wait 0.5\n\nshot a b.png\nquit\n";
        assert_eq!(
            parse(script).unwrap(),
            vec![
                Command::Lesson("your-first-light".into()),
                Command::Step(3),
                Command::Wait(0.5),
                Command::Shot(PathBuf::from("a b.png")),
                Command::Quit
            ]
        );
    }

    #[test]
    fn text_to_change_keeps_its_semicolons() {
        let commands =
            parse("replace delay.delay_millis(500); => delay.delay_millis(100);").unwrap();
        assert_eq!(
            commands,
            vec![Command::Replace(
                "delay.delay_millis(500);".into(),
                "delay.delay_millis(100);".into()
            )]
        );
    }

    #[test]
    fn a_script_can_say_what_it_expects_to_read() {
        let commands = parse("leave\nexpect bar One error; on line 25.").unwrap();
        assert_eq!(
            commands,
            vec![
                Command::Leave,
                Command::Expect("bar".into(), "One error; on line 25.".into())
            ]
        );
        assert!(parse("expect").unwrap_err().contains("WHERE"));
        assert!(parse("expect roof It builds")
            .unwrap_err()
            .contains("bar, lia, card, output, editor, ask, ask.box, chats, peek, pointer, caret, debug, zoom, window, light, port, serial, file, menu, find, box"));
        // The File menu, and the files of a person.
        assert_eq!(
            parse("file\nnew-sketch\nsave\nsave-as scratch\\class\\my light.rs\nopen-file scratch\\class\\my light.rs\nexpect file my light.rs").unwrap(),
            vec![
                Command::FileMenu,
                Command::NewSketch,
                Command::Save,
                Command::SaveAs(PathBuf::from("scratch\\class\\my light.rs")),
                Command::OpenFile(PathBuf::from("scratch\\class\\my light.rs")),
                Command::Expect("file".into(), "my light.rs".into())
            ]
        );
        assert!(parse("open-file").unwrap_err().contains("the path of a sketch"));
        assert!(parse("choose a file").unwrap_err().contains("choose open"));
        // The pointer of the mouse, and a line typed to a board.
        assert_eq!(
            parse("point toggle\nclick\nclick ctrl\nclick right\npoint away\nexpect pointer menu: toggle").unwrap(),
            vec![
                Command::Point("toggle".into()),
                Command::Click(String::new()),
                Command::Click("ctrl".into()),
                Command::Click("right".into()),
                Command::Point("away".into()),
                Command::Expect("pointer".into(), "menu: toggle".into())
            ]
        );
        assert!(parse("click twice").unwrap_err().contains("click ctrl"));
        // The card about a failure has a name of its own: Lia's words are not shown then.
        assert_eq!(
            parse("expect card Nothing was sent.").unwrap(),
            vec![Command::Expect("card".into(), "Nothing was sent.".into())]
        );
        assert_eq!(
            parse("expect zoom 120 %\nexpect window full screen").unwrap(),
            vec![
                Command::Expect("zoom".into(), "120 %".into()),
                Command::Expect("window".into(), "full screen".into())
            ]
        );
    }

    #[test]
    fn the_menus_and_what_they_do_to_the_text_can_be_worked() {
        let script = "menu tools board\nmenu none\ndo format\nwait-format\nfind led; x\nfind-how case word\nreplace-with light\nreplace-with\nselect lines 3 5\nbox 12\nbox-enter; box-close\nbreak 14; run-to 14\ngroup Sensors\nnew-sketch blink\nnew-sketch\nsketch rename blink-2\nexpect menu Auto format [Ctrl+T]";
        assert_eq!(
            parse(script).unwrap(),
            vec![
                Command::Menu("tools board".into()),
                Command::Menu("none".into()),
                Command::Do("format".into()),
                Command::WaitFormat,
                // What is looked for may hold a `;`: the line is not cut at it.
                Command::Find("led; x".into()),
                Command::FindHow("case word".into()),
                Command::ReplaceWith("light".into()),
                Command::ReplaceWith(String::new()),
                Command::Select("lines 3 5".into()),
                Command::Box("12".into()),
                Command::BoxEnter,
                Command::BoxClose,
                Command::Break(14),
                Command::RunTo(14),
                Command::Group("Sensors".into()),
                Command::NewAs("blink".into()),
                Command::NewSketch,
                Command::Sketch("rename".into(), "blink-2".into()),
                Command::Expect("menu".into(), "Auto format [Ctrl+T]".into()),
            ]
        );
        assert!(parse("menu").unwrap_err().contains("the name of a menu"));
        assert!(parse("find-how loudly").unwrap_err().contains("plain, case, word"));
        assert!(parse("sketch blink").unwrap_err().contains("sketch open|rename"));
        assert!(parse("sketch burn blink").unwrap_err().contains("opened, renamed"));
        assert!(parse("new-sketch web").unwrap_err().contains("frame, blink or hello"));
        assert!(parse("break here").unwrap_err().contains("whole number"));
        // A lesson marks a line without taking a mark off that is there.
        assert_eq!(parse("break-at 22").unwrap(), vec![Command::BreakAt(22)]);
    }

    #[test]
    fn the_window_and_the_size_of_the_text_can_be_worked() {
        let script = "fullscreen\nzoom in; zoom 150\ndrag lia 400\ntuck 0.5\nclosing 1.4\npose Bye";
        assert_eq!(
            parse(script).unwrap(),
            vec![
                Command::Fullscreen,
                Command::Zoom("in".into()),
                Command::Zoom("150".into()),
                Command::Drag("lia".into(), 400.0),
                Command::Tuck(0.5),
                Command::Closing(1.4),
                Command::Pose("Bye".into()),
            ]
        );
        assert!(parse("zoom").unwrap_err().contains("in, out, reset, fit"));
        assert!(parse("drag lia").unwrap_err().contains("POINTS"));
        assert!(parse("drag lia wide").unwrap_err().contains("number of points"));
        assert!(parse("closing soon").unwrap_err().contains("seconds"));
        assert_eq!(parse("opening 2.6").unwrap(), vec![Command::Opening(2.6)]);
        assert!(parse("opening").unwrap_err().contains("seconds"));
        assert!(parse("opening soon").unwrap_err().contains("seconds"));
    }

    #[test]
    fn a_command_that_is_wrong_says_what_is_wrong() {
        assert!(parse("lesson").unwrap_err().contains("needs"));
        assert!(parse("step two").unwrap_err().contains("whole number"));
        assert!(parse("flash").unwrap_err().contains("not a command"));
        assert!(parse("monitor loudly").unwrap_err().contains("monitor off"));
        assert!(parse("serial stop").unwrap_err().contains("hold, go"));
        assert!(parse("serial save").unwrap_err().contains("save PATH"));
        assert!(parse("replace a b").unwrap_err().contains("=>"));
    }

    #[test]
    fn a_script_touches_a_board_only_when_its_port_was_named_for_it() {
        // The words exist, for a run on a real board that a tool has made sure of.
        assert_eq!(
            parse("port COM9\nupload\nwait-build\nmonitor\nsend blink 200\nmonitor off").unwrap(),
            vec![
                Command::Port("COM9".into()),
                Command::Upload,
                Command::WaitBuild,
                Command::Monitor(true),
                Command::Send("blink 200".into()),
                Command::Monitor(false),
            ]
        );
        assert!(parse("send").unwrap_err().contains("the line to send"));
        // They do nothing unless exactly the chosen port was named by whoever started
        // the run.
        assert!(!may_use("COM9", None));
        assert!(!may_use("COM9", Some("")));
        assert!(!may_use("COM9", Some("COM8")));
        assert!(!may_use("COM9", Some("COM99")));
        assert!(!may_use("", Some("")), "no port is no permission");
        assert!(may_use("COM9", Some("COM9")));
        assert!(may_use("COM9", Some("com9")));
    }

    #[test]
    fn no_script_that_comes_with_liyab_touches_a_board() {
        // The scripts of tools/scripts work the window on any computer, with whatever is
        // plugged in. None of them may upload, open the monitor or choose a port.
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/scripts");
        let mut read = 0;
        for entry in std::fs::read_dir(&folder).expect("tools/scripts") {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|extension| extension != "script") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let commands = parse(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            for command in &commands {
                assert!(
                    !matches!(
                        command,
                        Command::Upload | Command::Monitor(true) | Command::Port(_) | Command::Send(_)
                    ),
                    "{} has {command:?}",
                    path.display()
                );
                // Nor may one show a window of Windows, which nothing there would answer.
                assert!(!matches!(command, Command::Choose(_)), "{} has {command:?}", path.display());
            }
            read += 1;
        }
        assert!(read >= 16, "only {read} scripts were found in {}", folder.display());
    }

    #[test]
    fn a_script_saved_with_a_mark_at_its_start_is_read() {
        let commands = parse("\u{feff}# written in Notepad\nexample blink\nquit\n").unwrap();
        assert_eq!(
            commands,
            vec![Command::Example("blink".into()), Command::Quit]
        );
        assert_eq!(parse("\u{feff}quit").unwrap(), vec![Command::Quit]);
    }
}
