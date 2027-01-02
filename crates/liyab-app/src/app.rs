//! What Liyab is doing at any moment, and what happens when something is pressed.
//!
//! The window is drawn from this state sixty times a second (`ui_*.rs`); nothing here
//! draws. A build runs beside the application and is asked for news once a frame.

use crate::guide::Guide;
use crate::highlight::Highlighter;
use crate::motion::Want;
use crate::script::Command;
use crate::settings::Settings;
use crate::studio::{Cue, Shelf, Studio};
use liyab_core::boards::{self, Board, Standing};
use liyab_core::explain::{self, Help};
use liyab_core::lessons::{self, Check, Lesson, Step};
use liyab_core::paths::{file_name, Paths};
use liyab_core::ports::{self, Monitor, Port};
use liyab_core::runner::{self, Diagnostic, Event, Job, Kind, Level, Outcome};
use liyab_core::toolchain::{self, Found};
use liyab_core::{examples, placeholders, project, upload};
use crate::outro::{Leaving, Tuck};
use liyab_mascot::{Mood, Pose};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::time::Instant;

/// What a run is started with.
#[derive(Default)]
pub struct Args {
    /// The commands of a script, if the run is worked by one.
    pub commands: Vec<Command>,
    /// A plain window was asked for: `--windowed`, a size, or a window off the screen.
    pub plain_window: bool,
}

/// Set when a script found the window saying something other than what it expected, or
/// did not get a picture it asked for.
static SCRIPT_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether an `expect` of a script did not hold in this run, or a picture it asked for did
/// not come. The run then ends with a code that is not nought, so whoever started the
/// script knows.
pub fn script_failed() -> bool {
    SCRIPT_FAILED.load(std::sync::atomic::Ordering::Relaxed)
}

/// How many seconds a script waits for a picture it asked for before it gives the run up.
const PICTURE_PATIENCE: f64 = 20.0;

/// What a script does next about the pictures it asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Picture {
    /// None is waited for: the script goes on.
    Go,
    /// One has not come yet: nothing else is done in this frame.
    Wait,
    /// One was asked for too long ago to be coming still.
    Lost,
}

/// A picture is of the frame after the one that asked for it, and the script is worked
/// before the frame is drawn. So until the picture has come the script does nothing else,
/// however long a frame takes: going on by the clock alone let the next command into the
/// picture whenever a frame took longer than the wait.
fn picture_asked_for(waited_for: usize, asked: f64, now: f64) -> Picture {
    if waited_for == 0 {
        Picture::Go
    } else if now < asked + PICTURE_PATIENCE {
        Picture::Wait
    } else {
        Picture::Lost
    }
}

/// The lists on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rail {
    Sketches,
    Examples,
    Lessons,
    Boards,
    Tools,
    Libraries,
}

impl Rail {
    pub const ALL: [Rail; 6] = [
        Rail::Lessons,
        Rail::Examples,
        Rail::Libraries,
        Rail::Sketches,
        Rail::Boards,
        Rail::Tools,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Rail::Sketches => "Sketches",
            Rail::Examples => "Examples",
            Rail::Lessons => "Lessons",
            Rail::Boards => "Boards",
            Rail::Tools => "Tools",
            Rail::Libraries => "Libraries",
        }
    }

    pub fn named(name: &str) -> Option<Rail> {
        Rail::ALL
            .into_iter()
            .find(|rail| rail.title().eq_ignore_ascii_case(name))
    }
}

/// The tabs under the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Output,
    Problems,
    Serial,
    Debug,
}

/// What the panel on the right shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Lia,
    Ask,
    Board,
}

/// What the window of Windows that chooses a file is wanted for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileWanted {
    /// A sketch to open, from anywhere on the computer.
    Open,
    /// A place and a name to save what is in the editor under.
    SaveAs,
}

/// What was asked for while the editor held changes that were not saved. It waits until
/// the student has said what becomes of them, and is done then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pending {
    /// An example to open, by its id.
    Example(String),
    /// A sketch of the sketchbook to open.
    Sketch(PathBuf),
    /// A file from anywhere to open.
    File(PathBuf),
    /// A new sketch, and what it starts as.
    New(String),
    /// A new, separate practice sketch made by the offline coach.
    Coached(liyab_core::tutor::Practice),
    /// A lesson to open, by its id, and the step to begin at.
    Lesson(String, usize),
    /// Closing Liyab.
    Leave,
}

impl Pending {
    /// What is about to happen, in a sentence for the window that asks.
    pub fn words(&self) -> String {
        let name = |path: &PathBuf| {
            path.file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default()
        };
        match self {
            Pending::Example(id) => format!("The example {id} is about to take its place in the editor."),
            Pending::Sketch(path) | Pending::File(path) => {
                format!("{} is about to take its place in the editor.", name(path))
            }
            Pending::New(_) | Pending::Coached(_) => "A new sketch is about to take its place in the editor.".to_string(),
            Pending::Lesson(..) => "A lesson is about to take the editor.".to_string(),
            Pending::Leave => "Liyab is about to close.".to_string(),
        }
    }
}

/// Where the program in the editor came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// A sketch of the user's, kept in this file.
    Sketch(PathBuf),
    Example(String),
    Lesson {
        lesson: String,
        program: String,
    },
}

/// The program in the editor.
pub struct Buffer {
    pub name: String,
    pub origin: Origin,
    pub text: String,
    /// The text as it was loaded or last saved.
    pub saved: String,
}

impl Buffer {
    pub fn changed(&self) -> bool {
        self.text != self.saved
    }

    /// The name of the hidden project it is built in.
    pub fn project_name(&self) -> String {
        match &self.origin {
            Origin::Sketch(_) => self.name.clone(),
            Origin::Example(id) => format!("example-{id}"),
            Origin::Lesson { lesson, program } => format!("lesson-{lesson}-{program}"),
        }
    }

    /// Whether there is no program here: the board is one Liyab has nothing to open for.
    pub fn is_nothing(&self) -> bool {
        self.text.is_empty() && matches!(&self.origin, Origin::Example(id) if id.is_empty())
    }

    /// One word for where it came from, shown beside its name.
    pub fn kind(&self) -> &'static str {
        match self.origin {
            Origin::Sketch(_) => "sketch",
            Origin::Example(_) => "example",
            Origin::Lesson { .. } => "lesson",
        }
    }
}

/// How a line under the editor is colored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Dim,
    Good,
    Bad,
    Warn,
    /// Said by Liyab itself, not by the compiler.
    Ours,
}

pub struct OutLine {
    pub tone: Tone,
    pub text: String,
}

/// How the last build or upload went.
#[derive(Clone, Debug, PartialEq)]
pub enum Last {
    Nothing,
    Built { seconds: f32, bytes: Option<u64> },
    BuildFailed,
    Uploaded { seconds: f32 },
    UploadFailed,
}

/// A lesson that is open.
pub struct LessonRun {
    pub lesson: &'static Lesson,
    pub step: usize,
    /// How many builds had passed and failed, and uploads been made, when the step was
    /// shown: what happens after that is the student's doing.
    pub passed_before: u32,
    pub failed_before: u32,
    pub uploads_before: u32,
    /// How many questions Lia had been asked when the step was shown.
    pub asks_before: u32,
    /// How many words had been looked into, and how many definitions gone to, when the
    /// step was shown.
    pub looks_before: (u32, u32),
    /// Whether what the step asks for was seen to be done. It stays done.
    pub ticked: bool,
    /// The choice picked for the step's question.
    pub picked: Option<usize>,
    /// The programs of the lesson that were put in the editor since it was opened. A
    /// program is put there as the lesson has it once. After that it is the student's.
    pub loaded: Vec<String>,
    /// What was in the editor when the lesson was opened, when that was a sketch or an
    /// example: leaving the lesson puts it back.
    pub came_from: Option<Origin>,
    /// How often each line of a menu had been done when the step was shown.
    pub chosen_before: HashMap<String, u32>,
    /// A program of the lesson that was saved as a sketch while the lesson was open, by its
    /// name, and where. A step that lights no lines leaves that sketch in the editor.
    pub kept: Option<(String, PathBuf)>,
}

impl LessonRun {
    pub fn current(&self) -> &'static Step {
        &self.lesson.steps[self.step]
    }

    pub fn is_last(&self) -> bool {
        self.step + 1 == self.lesson.steps.len()
    }
}

/// Why a program cannot be built now.
pub struct Blocked {
    /// One sentence for the bar at the bottom.
    pub short: String,
    /// All of it, a sentence each, for the Output tab and for Lia.
    pub whole: Vec<String>,
    /// Whether it is the board Liyab cannot build for, and not a tool to install.
    pub is_the_board: bool,
}

/// A question to Lia whose answer is not there yet. Her two networks read the question and up to four
/// notes for it, a fifth of a second on a quick computer and about one on a slow one, so that is done
/// beside the window, which goes on moving.
struct Pondering {
    answer: std::sync::mpsc::Receiver<liyab_core::tutor::Answer>,
}

/// What Lia explains about the last failure.
pub struct Trouble {
    /// The error itself, when it is one of the compiler's with a place.
    pub diagnostic: Option<Diagnostic>,
    pub help: Option<Help>,
    /// A sentence of Liyab's own about this one failure, with its names in it: the port
    /// that is locked or is another board's, when it was Liyab that refused, or the chip
    /// a tool found where another was expected. It is in plain words already. The card
    /// shows it in the place of what the failure means in general.
    pub said: Option<String>,
    /// The line of the sketch to go to, when nothing failed: something of the student's
    /// own still has to be written there before an upload makes sense, the name of their
    /// network in the place of a placeholder. The card is amber then and not red, and
    /// it has a button that goes to that line.
    pub before: Option<usize>,
}

impl Trouble {
    /// What the card says first: a title, when the failure is one that has been put in
    /// plain words, and under it the sentence about this one failure, or what such a
    /// failure means. `after_upload` says whose words the Output tab holds when nobody
    /// has put them plainly: an upload has no compiler in it.
    pub fn words(&self, after_upload: bool) -> (Option<&'static str>, &str) {
        let title = self.help.as_ref().map(|help| help.title);
        let under = match (&self.said, &self.help) {
            // A sentence with the names in it says more than the general one.
            (Some(said), _) => said.as_str(),
            (None, Some(help)) => help.means,
            (None, None) if after_upload => {
                "I have no plain words for this one yet. What the tool that sends the program said is in the Output tab."
            }
            (None, None) => {
                "I have no plain words for this one yet. What the compiler says about it is in the Output tab."
            }
        };
        (title, under)
    }
}

/// A sketch of the sketchbook, as the list at the left shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchRow {
    pub path: PathBuf,
    /// When its file was last written.
    pub saved: Option<std::time::SystemTime>,
    /// How many lines it has.
    pub lines: usize,
    /// How many files lie beside it.
    pub files: usize,
}

/// Transient view state, independent of the selected sketch and the serial connection.
#[derive(Default)]
pub struct Workspace {
    pub focus: bool,
    pub dock_open: bool,
    pub lesson_filter: String,
    pub caret: Option<(usize, usize)>,
    /// What is selected in the editor, from a byte of the sketch to a byte, as the
    /// editor last drew it. The two are the same where there is only the cursor.
    pub selection: (usize, usize),
    /// The lines of a step that were last brought into view, and how high the editor
    /// was then: they are brought into view again when either changes.
    pub lit_seen: Option<(usize, usize, i32)>,
    /// The error whose card is open in full while a lesson is open. In a lesson the
    /// card is short until more of it is asked for, so the step stays in view.
    pub trouble_whole: Option<String>,
    /// An answer was just given: what Lia says about it is brought into view once.
    pub reveal_answer: bool,
    /// The size of the editor's text is to be made to fit the longest line, the next
    /// time the editor is drawn and its width is known.
    pub fit_zoom: bool,
    /// The plotter has the wide part of the Serial tab: Tools, Serial plotter.
    pub plot_wide: bool,
}

impl Workspace {
    pub fn toggle_focus(&mut self) {
        self.focus = !self.focus;
    }

    pub fn reveal_dock(&mut self) {
        self.dock_open = true;
    }
}

pub struct App {
    pub paths: Paths,
    pub found: Found,
    pub settings: Settings,
    pub board: &'static Board,
    pub ports: Vec<Port>,
    pub port: String,
    ports_asked: f64,

    pub workspace: Workspace,
    pub rail: Option<Rail>,
    pub tab: Tab,
    pub side: Side,
    pub open_shelves: HashSet<String>,

    pub buffer: Buffer,
    /// The other files of the program: the one whose tab is in front, if one is.
    pub data: crate::ui_data::Data,
    pub highlighter: Highlighter,
    /// A line to put the cursor on and bring into view, counted from one.
    pub jump_to: Option<usize>,
    /// Looking inside a word of the sketch: the panel that is open, what was asked for,
    /// and the way back from a definition.
    pub looking: crate::ui_peek::Looking,

    pub job: Option<Job>,
    /// Get ready, once it was pressed: what it installs and how far it is.
    pub ready: Option<crate::ui_ready::Ready>,
    upload_after: bool,
    /// The last line the compiler wrote about what it is doing.
    pub doing: String,
    pub output: Vec<OutLine>,
    pub problems: Vec<Diagnostic>,
    pub last: Last,
    pub last_at: f64,
    pub passed: u32,
    pub failed: u32,
    pub uploads: u32,
    program: Option<PathBuf>,
    /// The text that is being built, and the text of the last build that passed: so it
    /// can be seen whether the editor was changed since.
    building_text: String,
    pub built_text: Option<String>,
    pub trouble: Option<Trouble>,
    /// Whether this chip was built for before, so the first long build can be announced.
    pub first_build: bool,

    pub lesson: Option<LessonRun>,
    /// What Lia says when no lesson is open.
    pub said: String,
    pub said_at: f64,
    pub studio: Studio,

    pub monitor: Option<Monitor>,
    /// The monitor was open when an upload began. It is opened again when the upload has
    /// ended well, as soon as the port is there, and is tried for until this moment.
    monitor_again: Option<f64>,
    /// When opening it again was last tried.
    monitor_tried: f64,
    /// Whether the monitor was open when the upload that is running began.
    monitor_was_open: bool,
    pub heard: VecDeque<String>,
    /// The time of day at which each of those lines came, as the clock of this computer read.
    pub heard_at: VecDeque<String>,
    /// How the Serial tab shows them: held still, with the times, each name on its own scale.
    pub serial: crate::ui_serial::Shown,
    pub to_send: String,
    /// The numbers the board sent, by their names, for the plot.
    pub plotted: crate::ui_serial::Plotted,

    /// A message for the bar at the bottom that passes after a while.
    pub notice: Option<(String, f64)>,
    /// Where things are on the screen, so a lesson can point at them.
    pub places: HashMap<&'static str, egui::Rect>,
    /// How many questions Lia has been asked in this run.
    pub asks: u32,
    /// The question whose answer is being worked out beside the window.
    pondering: Option<Pondering>,
    /// Round 30: what was asked of Lia and what she said, on this computer, and the page that shows it.
    pub(crate) chats: liyab_core::chats::Chats,
    pub(crate) chat_page: crate::ui_chats::ChatPage,
    /// Which of them stands in Ask.
    pub(crate) chat_at: Option<u64>,
    /// A script asked for the list of ports to be opened, for a picture of it.
    pub open_port_list: bool,
    /// The menus at the top: which is open, and what a script or a lesson asked of them.
    pub menus: crate::menus::Menus,
    /// How often each line of a menu was done since Liyab was opened, by its name: a
    /// step of a lesson that asks for one sees that it was done.
    pub chosen: HashMap<String, u32>,
    /// Finding a text in the sketch, and writing another in its place.
    pub find: crate::ui_find::Find,
    /// The small window that asks for one thing: a line to go to, another name.
    pub asking: Option<crate::ui_find::Asking>,
    /// Its box is to be given the keys when it is next drawn.
    pub asking_focus: bool,
    /// The menu of the right button is to be put away at the next frame: a step of a
    /// lesson went on, a script said `menu none`, or a small window took its place.
    pub close_menus_soon: bool,
    /// Enter is to be pressed in it: a script asked for that.
    pub asking_enter: bool,
    /// Its second button is to be pressed: a script asked for that.
    pub asking_other: bool,
    /// Whether a run worked by a script is asked what becomes of changes that are not
    /// saved, as a person always is. The scripts written before the question existed
    /// change programs and go on: for them Liyab keeps the changes without asking, as
    /// it did then. `ask-to-save` turns the question on for the rest of a run.
    pub asks_to_save: bool,
    /// The words the editor offers at the cursor, while their list is open.
    pub offering: Option<crate::ui_offer::Offering>,
    /// The list is to be opened where the cursor is: Ctrl+Space, or a script. With
    /// `true` it was asked for, and opens also where nothing was typed yet.
    pub offer_wanted: Option<bool>,
    /// What is to be done to the text of the editor when it is next drawn.
    pub edits: Vec<crate::ui_find::Edit>,
    /// A place in the text to bring into view, in letters from its start.
    pub reveal: Option<usize>,
    /// What a run worked by a script cut or copied. It never touches the clipboard of
    /// the computer, which belongs to whoever sits at it.
    pub copied: Option<String>,
    /// rustfmt at work beside the window, until it hands back what it made.
    pub(crate) tidying: Option<crate::ui_find::Tidying>,
    /// The file the sketch was last archived into.
    pub archived: Option<PathBuf>,
    /// The sketches of the sketchbook as they were last read, and when: the folder is
    /// not read again for every frame.
    sketch_rows: std::cell::RefCell<Option<(f64, Vec<SketchRow>)>>,
    /// Where each row of the Sketches list is on the screen, for a script that opens
    /// the menu of one.
    pub sketch_places: Vec<(PathBuf, egui::Rect)>,
    /// The groups of the Examples list that are open, by their names.
    pub open_groups: HashSet<String>,
    /// What is typed in the box that searches the examples.
    pub example_filter: String,
    /// How many lines the sketch had when the editor was last drawn, and the line the
    /// cursor was on: a breakpoint follows its line when lines are put in above it.
    pub(crate) lines_before: (usize, usize),
    /// The window of Windows that chooses a file is to be shown, before the next frame
    /// is drawn: File, Open or File, Save as was pressed.
    pub file_wanted: Option<FileWanted>,
    /// The light and the pointer of the step that is open.
    pub guide: Guide,

    script: VecDeque<Command>,
    /// What a script is typing into the editor, and when its next key goes down.
    keys_to_type: VecDeque<char>,
    /// What a script does with the pointer of the mouse: for each frame to come, what a
    /// mouse would have sent in it, and whether Ctrl is held meanwhile. The window takes
    /// them as it takes the mouse itself.
    pub(crate) pointer_frames: VecDeque<(Vec<egui::Event>, bool)>,
    /// Where the pointer of a script is.
    pub(crate) pointer_at: Option<egui::Pos2>,
    next_key: f64,
    waiting_until: f64,
    waiting_for_build: bool,
    waiting_for_ready: bool,
    waiting_for_format: bool,
    shots: VecDeque<PathBuf>,
    /// When a script last asked for a picture. See `picture_asked_for`.
    shot_asked: f64,
    /// How long drawing took, added up, and over how many frames: for measuring.
    cost: (f64, u32),
    /// The same as the window toolkit counts it, which has more of the frame in it.
    cost_whole: (f64, u32),
    quitting: bool,
    pub scripted: bool,
    /// Writes the settings down soon after they change. See `settings::Keeper`.
    kept: crate::settings::Keeper,
    /// How long she thinks before an answer in Ask in a run worked by a script: nought,
    /// unless the script says otherwise, so that an answer can be read at once.
    thinks_for: f64,
    started: Instant,

    /// Whether the window fills the whole screen, as far as Liyab asked for it.
    pub full_screen: bool,
    /// The whole screen is asked for on the first frame, once there is a window.
    fill_first: bool,
    /// The closing that is playing, and whether it has played: then the window may close.
    pub leaving: Option<Leaving>,
    pub left: bool,
    /// The window on its way to the taskbar or back from it.
    pub tuck: Option<Tuck>,
}

pub(crate) const HELLO: &str = "Hello, I am Lia. Want to make your first LED blink?";
/// How long she thinks before she answers in Ask, in seconds: long enough to be seen to.
pub(crate) const THINKS_FOR: f64 = 0.65;
/// Where the chats with Lia are kept, in Liyab's home.
const CHATS_FILE: &str = "chats.jsonl";

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, args: Args) -> App {
        crate::theme::apply(&cc.egui_ctx);
        // The window answers Windows when it asks whether to open a drive: see `autoplay`.
        {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(RawWindowHandle::Win32(window)) = cc.window_handle().map(|handle| handle.as_raw()) {
                crate::autoplay::answer_for(window.hwnd.get());
                // The window of Windows that chooses a file stands on this one.
                crate::files::belongs_to(window.hwnd.get());
                // And in a run that a script works aside, it never takes the keyboard.
                crate::aside::keep_behind(window.hwnd.get());
            }
        }
        let paths = Paths::find();
        let found = toolchain::look(&paths);
        let settings = Settings::load(&paths.settings());
        let board = boards::find(&settings.board).unwrap_or_else(|| {
            boards::find("esp32-c3-supermini").expect("the first board is listed")
        });
        let ports = ports::list();
        // The port of the last run is taken again, unless it has been locked since. A
        // locked port is never chosen.
        // Nor is a port that is known to be another board than the one that is chosen:
        // the name of a port can go to another device between two runs.
        let remembered = ports.iter().any(|port| {
            port.name == settings.port
                && !port.locked_by(&settings.locked_ports)
                && !ports::is_another_board(port, board.id)
        });
        let port = if remembered {
            settings.port.clone()
        } else {
            ports::likely_for(&ports, &settings.locked_ports, board.id)
                .map(|port| port.name.clone())
                .unwrap_or_default()
        };
        let scripted = !args.commands.is_empty();
        let chats = if scripted { liyab_core::chats::Chats::for_now() } else { liyab_core::chats::Chats::open(paths.home.join(CHATS_FILE)) };
        let show_intro = !scripted && !settings.reduced_motion && !settings.skip_intro;
        // Ctrl and plus is for the text of the editor here, not for the whole window.
        cc.egui_ctx
            .options_mut(|options| options.zoom_with_keyboard = false);
        let fill_first = crate::outro::fills_the_screen(scripted, args.plain_window, &settings);
        // As the file has them: that Liyab was opened once more is the first thing to be
        // written down.
        let kept = crate::settings::Keeper::new(&settings);
        let mut settings = settings;
        if !scripted {
            settings.starts = settings.starts.saturating_add(1);
        }
        let mut app = App {
            buffer: Buffer {
                name: String::new(),
                origin: Origin::Example(String::new()),
                text: String::new(),
                saved: String::new(),
            },
            first_build: false,
            paths,
            found,
            settings,
            board,
            ports,
            port,
            ports_asked: 0.0,
            workspace: Workspace::default(),
            rail: Some(Rail::Lessons),
            tab: Tab::Output,
            side: Side::Lia,
            open_shelves: HashSet::new(),
            data: Default::default(),
            highlighter: Highlighter::default(),
            jump_to: None,
            looking: Default::default(),
            job: None,
            ready: None,
            upload_after: false,
            doing: String::new(),
            output: Vec::new(),
            problems: Vec::new(),
            last: Last::Nothing,
            last_at: 0.0,
            passed: 0,
            failed: 0,
            uploads: 0,
            program: None,
            building_text: String::new(),
            built_text: None,
            trouble: None,
            lesson: None,
            said: HELLO.to_string(),
            said_at: 0.0,
            studio: Studio::new(show_intro),
            monitor: None,
            heard: VecDeque::new(),
            heard_at: VecDeque::new(),
            serial: Default::default(),
            to_send: String::new(),
            plotted: Default::default(),
            notice: None,
            places: HashMap::new(),
            asks: 0,
            pondering: None,
            // A run that a script works begins with none and leaves none behind.
            chats,
            chat_page: Default::default(),
            chat_at: None,
            monitor_again: None,
            monitor_tried: 0.0,
            monitor_was_open: false,
            open_port_list: false,
            menus: Default::default(),
            chosen: HashMap::new(),
            find: Default::default(),
            asking: None,
            asking_focus: false,
            close_menus_soon: false,
            asking_enter: false,
            asking_other: false,
            asks_to_save: false,
            offering: None,
            offer_wanted: None,
            edits: Vec::new(),
            reveal: None,
            copied: None,
            tidying: None,
            archived: None,
            sketch_rows: std::cell::RefCell::new(None),
            sketch_places: Vec::new(),
            open_groups: HashSet::new(),
            example_filter: String::new(),
            lines_before: (0, 0),
            file_wanted: None,
            guide: Guide::default(),
            script: args.commands.into(),
            keys_to_type: VecDeque::new(),
            pointer_frames: VecDeque::new(),
            pointer_at: None,
            next_key: 0.0,
            waiting_until: 0.0,
            waiting_for_build: false,
            waiting_for_ready: false,
            waiting_for_format: false,
            shots: VecDeque::new(),
            shot_asked: 0.0,
            cost: (0.0, 0),
            cost_whole: (0.0, 0),
            quitting: false,
            scripted,
            kept,
            thinks_for: 0.0,
            started: Instant::now(),
            full_screen: false,
            fill_first,
            leaving: None,
            left: false,
            tuck: None,
        };
        app.open_first_program();
        // The first group of the examples is open when their list is first looked at.
        if let Some((group, _)) = examples::groups(app.board.family).first() {
            app.open_groups.insert(group.to_string());
        }
        // Opening the first program made her speak of it. She greets first, with a wave.
        app.said = HELLO.to_string();
        app.studio.gesture(Pose::Wave, 0.0, 2.6);
        // The shelf with the next lesson to take starts open.
        if let Some(next) = app.next_lesson() {
            app.open_shelves.insert(next.shelf.clone());
        }
        app
    }

    /// Seconds since the application started.
    pub fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    /// Shows the editor alone, or brings the lists and Lia back beside it.
    pub fn toggle_focus(&mut self) {
        self.workspace.toggle_focus();
        // Her hands go apart for more room, and together again.
        let now = self.now();
        let pose = if self.workspace.focus {
            Pose::Wide
        } else {
            Pose::Pinch
        };
        self.studio.fidget(pose, now, 1.4);
    }

    pub fn building(&self) -> bool {
        self.job.is_some()
    }

    // ----- what is in the editor -----

    /// Puts the sketch that was open last time in the editor, or the first example.
    fn open_first_program(&mut self) {
        if let Some(name) = self.settings.sketch.clone() {
            let path = self.paths.sketchbook().join(&name);
            if self.open_sketch(&path).is_ok() {
                return;
            }
        }
        let first = examples::for_family(self.board.family)
            .first()
            .map(|example| example.id);
        match first {
            Some(id) => self.open_example(id),
            None => {
                self.buffer = Buffer {
                    name: "empty".into(),
                    origin: Origin::Example(String::new()),
                    text: String::new(),
                    saved: String::new(),
                }
            }
        }
    }

    /// Keeps what the user changed before the editor is given something else. A sketch
    /// goes to its file. A changed example becomes a sketch. A lesson's program is the
    /// lesson's, and is let go.
    fn keep_changes(&mut self) {
        if !self.buffer.changed() {
            return;
        }
        match self.buffer.origin.clone() {
            Origin::Sketch(_) => {
                if let Err(error) = self.save() {
                    self.warn(error);
                }
            }
            Origin::Example(id) if !id.is_empty() => match self.save_as_new(&id) {
                Ok(name) => self.note(format!(
                    "Your changes to {id} were kept as the sketch {name}."
                )),
                Err(error) => self.warn(error),
            },
            _ => {}
        }
    }

    fn set_buffer(&mut self, name: String, origin: Origin, text: String) {
        // What the bar was saying was about the program that is leaving.
        self.notice = None;
        self.data_close();
        self.keep_changes();
        // A build that is running is of the program that is leaving.
        self.stop_a_build();
        self.buffer = Buffer {
            name,
            origin,
            saved: text.clone(),
            text,
        };
        self.forget_the_build();
        self.workspace.caret = None;
        if self.tab != Tab::Serial {
            self.tab = Tab::Output;
            self.workspace.dock_open = false;
        }
        self.jump_to = None;
    }

    /// Forgets how the last build went and what the compiler said. The program or the
    /// board it was for is no longer the one on the screen, and what is there now has not
    /// been built.
    pub fn forget_the_build(&mut self) {
        // What was looked into belonged to the program that was there. How often a word
        // has been looked into is kept: a lesson counts from where it was.
        self.looking = self.looking.afresh();
        self.studio.clear();
        self.last = Last::Nothing;
        self.program = None;
        self.built_text = None;
        self.output.clear();
        self.problems.clear();
        self.trouble = None;
    }

    /// The text the problems are about: that of the last build, whether it passed or not. The
    /// marks in the editor follow the lines from there.
    ///
    /// Until 24 December 2026 it was the text of the last build that passed. A sketch that had
    /// built once, and then got a line with an error in it, showed no red mark on that line:
    /// against the text that had passed, the line was a changed one.
    pub(crate) fn text_of_the_problems(&self) -> Option<&str> {
        if self.building_text.is_empty() {
            self.built_text.as_deref()
        } else {
            Some(&self.building_text)
        }
    }

    /// Stops a build that is running. An upload is let finish: a board with half a
    /// program on it does not start.
    fn stop_a_build(&mut self) {
        if self.job.as_ref().is_some_and(|job| job.kind == Kind::Build) {
            self.stop();
        }
    }

    pub fn open_example(&mut self, id: &str) {
        let Some(example) = examples::find(self.board.family, id) else {
            self.note(format!("There is no example called {id} for this board."));
            return;
        };
        self.set_buffer(
            example.id.to_string(),
            Origin::Example(example.id.to_string()),
            example.for_board(self.board),
        );
        // Its group stands open in the list, so that it is seen where it came from.
        self.open_groups.insert(example.group.to_string());
        if self.lesson.is_none() {
            self.say(format!("{}. {}", example.title, example.about));
            // She holds the sheet it is written on.
            let now = self.now();
            self.studio.fidget(Pose::Paper, now, 2.2);
        }
    }

    /// Opens the card of a Liyab library on the Libraries list, and says in the bar what
    /// the library is for.
    pub fn show_kit_library(&mut self, index: usize) {
        let Some(library) = project::KIT_LIBRARIES.get(index) else {
            return;
        };
        self.rail = Some(Rail::Libraries);
        if self.studio.shelf == Shelf::Crates {
            self.studio.shelf = Shelf::Liyab;
        }
        // A search that hides it would leave the card unseen.
        let hidden = !library.found_by(&self.studio.search.trim().to_ascii_lowercase());
        if hidden || (self.studio.shelf == Shelf::InUse && !library.used(&self.buffer.text)) {
            self.studio.search.clear();
            self.studio.shelf = Shelf::Liyab;
        }
        self.studio.chosen_kit = Some(index);
        self.note(format!("{}. {}", library.name, library.blurb));
        if self.lesson.is_none() {
            // She holds up a part: the board itself for what needs no wiring.
            let now = self.now();
            let pose = if library.group == project::KIT_BOARD_GROUP {
                Pose::Point
            } else {
                Pose::Chip
            };
            self.studio.fidget(pose, now, 1.8);
        }
    }

    /// Whether what was asked for has to wait: the editor holds changes that are not
    /// saved, to a sketch or to an example, and the student is asked what becomes of
    /// them before anything takes their place. The program of a lesson is the lesson's:
    /// it is let go as it always was.
    pub(crate) fn asks_first(&mut self, pending: Pending) -> bool {
        let asks = !self.scripted || self.asks_to_save;
        let the_students = match &self.buffer.origin {
            Origin::Sketch(_) => true,
            Origin::Example(id) => !id.is_empty(),
            Origin::Lesson { .. } => false,
        };
        if !asks || !the_students || !self.buffer.changed() {
            return false;
        }
        self.ask(crate::ui_find::Asking::Keep { pending });
        true
    }

    /// What becomes of the changes was said: they are saved, or let go, and then what
    /// waited is done.
    pub(crate) fn settle(&mut self, ctx: &egui::Context, pending: Pending, save: bool) {
        let origin = self.buffer.origin.clone();
        let saved_before = self.buffer.saved.clone();
        if save {
            if let Err(error) = self.save() {
                // Nothing is done while the changes could not be kept.
                self.warn(format!("It could not be saved, so nothing else was done: {error}"));
                return;
            }
        } else {
            // Let go: the editor is taken to be as it was saved, and is then replaced.
            self.buffer.saved = self.buffer.text.clone();
        }
        let origin_after_saving = self.buffer.origin.clone();
        match pending {
            Pending::Example(id) => self.show_example(&id),
            Pending::Sketch(path) => {
                if let Err(error) = self.open_sketch(&path) {
                    self.warn(error);
                }
            }
            Pending::File(path) => self.open_from(&path),
            Pending::New(kind) => self.new_sketch_as(&kind),
            Pending::Coached(draft) => self.open_coached_sketch(draft),
            Pending::Lesson(id, step) => self.open_lesson_at(&id, step),
            Pending::Leave => self.leave(ctx),
        }
        // What waited did not come about, and the changes were let go: they are still
        // in the editor, and still not saved.
        if !save && self.buffer.origin == origin && origin == origin_after_saving && !self.left && self.leaving.is_none() {
            self.buffer.saved = saved_before;
        }
    }

    /// Opens a sketch of the sketchbook because the student asked for it, and says so
    /// when it cannot be opened.
    pub fn open_sketch_asked(&mut self, path: &std::path::Path) {
        if matches!(&self.buffer.origin, Origin::Sketch(open) if open == path) {
            return;
        }
        if self.asks_first(Pending::Sketch(path.to_path_buf())) {
            return;
        }
        if let Err(error) = self.open_sketch(path) {
            self.warn(error);
        }
    }

    /// Opens an example because the student asked for it, and Lia shows it.
    pub fn show_example(&mut self, id: &str) {
        if self.asks_first(Pending::Example(id.to_string())) {
            return;
        }
        self.open_example(id);
        if self.lesson.is_none() {
            let until = self.now() + 3.4;
            self.studio.present(until, false);
        }
    }

    pub fn open_sketch(&mut self, path: &std::path::Path) -> Result<(), String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        self.show_sketch(path, text);
        Ok(())
    }

    /// Puts a sketch in the editor, and remembers it as the one that is open.
    fn show_sketch(&mut self, path: &std::path::Path, text: String) {
        let name = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .unwrap_or_else(|| "sketch".into());
        self.set_buffer(name, Origin::Sketch(path.to_path_buf()), text);
        self.remember_sketch(path);
    }

    /// Remembers a sketch as the one that is open, for the next start and for the list
    /// of recent files. One of the sketchbook is kept by its name, as it always was, and
    /// one from anywhere else by its whole path.
    pub(crate) fn remember_sketch(&mut self, path: &std::path::Path) {
        self.sketches_changed();
        let whole = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let in_the_sketchbook = whole.parent() == Some(self.paths.sketchbook().as_path());
        self.settings.sketch = if in_the_sketchbook {
            whole.file_name().map(|name| name.to_string_lossy().to_string())
        } else {
            Some(whole.to_string_lossy().to_string())
        };
        crate::files::remember(&mut self.settings.recent, &whole);
    }

    /// Opens a file a person chose, from anywhere on the computer: with File, Open, from
    /// the list of recent files, or because a script named it. Says what was opened, or
    /// why nothing was.
    pub fn open_from(&mut self, path: &std::path::Path) {
        let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        if self.asks_first(Pending::File(path.clone())) {
            return;
        }
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string());
        let folder = path
            .parent()
            .map(|folder| folder.display().to_string())
            .unwrap_or_default();
        if !crate::files::is_rust(&path) {
            self.note(format!(
                "{name} is not a file of Rust: the name of a sketch ends in .rs. Nothing was opened."
            ));
            return;
        }
        let size = match std::fs::metadata(&path) {
            Ok(found) if found.is_file() => found.len(),
            _ => {
                // It was moved or deleted: it leaves the list of recent files.
                crate::files::forget(&mut self.settings.recent, &path);
                self.note(format!(
                    "{name} is not in {folder} any more. Nothing was opened."
                ));
                return;
            }
        };
        if size > crate::files::LARGEST {
            self.note(format!(
                "{name} is {}: too large to be a sketch. Nothing was opened.",
                megabytes(size)
            ));
            return;
        }
        let text = match std::fs::read(&path).map(String::from_utf8) {
            Ok(Ok(text)) => text,
            Ok(Err(_)) => {
                self.note(format!(
                    "{name} is not text that Liyab can read. Nothing was opened."
                ));
                return;
            }
            Err(error) => {
                self.warn(format!("{name} could not be read: {error}. Nothing was opened."));
                return;
            }
        };
        self.show_sketch(&path, text);
        self.note(format!("Opened {name}, from {folder}."));
        // The whole path is in the line at the foot. In her words the folder is enough, and it is not cut off.
        self.say(format!(
            "{name}. A sketch of yours, kept in the folder {}. Ctrl+S saves what you change in it.",
            Self::folder_name(&path)
        ));
        // She holds the sheet it is written on.
        let now = self.now();
        self.studio.fidget(Pose::Paper, now, 2.2);
    }

    /// The folder a file lies in, by its own name; at the top of a drive, the drive.
    fn folder_name(file: &std::path::Path) -> String {
        let Some(folder) = file.parent() else {
            return String::new();
        };
        match folder.file_name() {
            Some(name) => name.to_string_lossy().to_string(),
            None => folder.display().to_string(),
        }
    }

    /// The sketches in the sketchbook, in the order a person reads their names:
    /// `blink`, then `blink-2`, and `blink-10` after `blink-9`.
    pub fn sketches(&self) -> Vec<PathBuf> {
        self.sketch_rows().into_iter().map(|row| row.path).collect()
    }

    /// The same, each with when it was last saved and how long it is. The folder is read
    /// at most twice a second, and at once after Liyab itself changed something in it.
    pub fn sketch_rows(&self) -> Vec<SketchRow> {
        let now = self.now();
        if let Some((read, rows)) = self.sketch_rows.borrow().as_ref() {
            if now - read < 0.5 {
                return rows.clone();
            }
        }
        let mut found: Vec<PathBuf> = std::fs::read_dir(self.paths.sketchbook())
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
            .collect();
        found.sort_by_cached_key(|path| reading_order(path));
        let rows: Vec<SketchRow> = found
            .into_iter()
            .map(|path| {
                let saved = std::fs::metadata(&path).and_then(|about| about.modified()).ok();
                let lines = std::fs::read(&path)
                    .map(|bytes| bytes.iter().filter(|byte| **byte == b'\n').count())
                    .unwrap_or(0);
                let files = liyab_core::data::list(&liyab_core::data::folder_of(&path)).len();
                SketchRow { path, saved, lines, files }
            })
            .collect();
        *self.sketch_rows.borrow_mut() = Some((now, rows.clone()));
        rows
    }

    /// Liyab changed something in the sketchbook: the folder is read again at once.
    pub(crate) fn sketches_changed(&self) {
        *self.sketch_rows.borrow_mut() = None;
    }

    /// The file the last build made, while what was built is still what is in the editor.
    pub(crate) fn program_built(&self) -> Option<PathBuf> {
        self.program.clone().filter(|program| program.is_file())
    }

    /// A file name in the sketchbook that is not taken: `blink.rs`, `blink-2.rs`.
    pub(crate) fn free_name(&self, wanted: &str) -> PathBuf {
        let base = file_name(wanted);
        let folder = self.paths.sketchbook();
        let mut number = 1;
        loop {
            let name = if number == 1 {
                format!("{base}.rs")
            } else {
                format!("{base}-{number}.rs")
            };
            let path = folder.join(name);
            if !path.exists() {
                return path;
            }
            number += 1;
        }
    }

    pub(crate) fn write_sketch(path: &std::path::Path, text: &str) -> Result<(), String> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)
                .map_err(|error| format!("{}: {error}", folder.display()))?;
        }
        std::fs::write(path, text).map_err(|error| format!("{}: {error}", path.display()))
    }

    /// Writes the editor's text as a new sketch, and gives its name. The editor is not
    /// changed.
    fn save_as_new(&mut self, wanted: &str) -> Result<String, String> {
        let path = self.free_name(wanted);
        Self::write_sketch(&path, &self.buffer.text)?;
        liyab_core::data::give(&self.other_files(), &path)?;
        Ok(path
            .file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .unwrap_or_default())
    }

    /// Saves what is in the editor. A sketch goes to its file; anything else becomes a
    /// sketch, and the editor is from then on that sketch.
    pub fn save(&mut self) -> Result<(), String> {
        match self.buffer.origin.clone() {
            Origin::Sketch(path) => {
                Self::write_sketch(&path, &self.buffer.text)?;
                self.buffer.saved = self.buffer.text.clone();
                let now = self.now();
                self.studio.fidget(Pose::Keep, now, 1.8);
                Ok(())
            }
            _ => {
                let path = self.free_name(&self.buffer.name);
                Self::write_sketch(&path, &self.buffer.text)?;
                // The files that came with an example go with the copy, and are the
                // person's own from here on.
                let front = self.data.open.clone();
                liyab_core::data::give(&self.other_files(), &path)?;
                self.buffer.saved = self.buffer.text.clone();
                self.buffer.name = path
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().to_string())
                    .unwrap_or_default();
                self.remember_sketch(&path);
                if let (Origin::Lesson { program, .. }, Some(run)) = (&self.buffer.origin, &mut self.lesson) {
                    run.kept = Some((program.clone(), path.clone()));
                }
                self.buffer.origin = Origin::Sketch(path);
                if let Some(name) = front {
                    self.data_open(&name);
                }
                self.note(format!("Saved as the sketch {}.", self.buffer.name));
                let now = self.now();
                self.studio.fidget(Pose::Keep, now, 1.8);
                Ok(())
            }
        }
    }

    /// Saves because a person asked for it, with the Save button, with File, Save or
    /// with Ctrl+S, and says in the bar that it is done.
    pub fn save_and_say(&mut self) {
        if self.buffer.is_nothing() {
            return;
        }
        // Ctrl+S saves what is in front. With a file of the sketch there, it is that file, and
        // the sketch with it when it was changed.
        let file = self.data.open.clone().filter(|_| self.data_folder().is_some());
        if let Some(name) = file {
            if self.data_save() && (!self.buffer.changed() || self.save().is_ok()) {
                self.note(format!("Saved {name}."));
            }
            return;
        }
        let was_a_sketch = matches!(self.buffer.origin, Origin::Sketch(_));
        match self.save() {
            Ok(()) if was_a_sketch => self.note(format!("Saved {}.rs.", self.buffer.name)),
            // What became a sketch just now has said so itself.
            Ok(()) => {}
            Err(error) => self.warn(error),
        }
    }

    /// Saves what is in the editor under a name and in a place a person chose. From then
    /// on the editor is that sketch. A file that is there already is written over: the
    /// window of Windows has asked before.
    pub fn save_as(&mut self, path: &std::path::Path) -> Result<(), String> {
        let whole = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let path = crate::files::as_rust(&whole);
        self.data_close();
        Self::write_sketch(&path, &self.buffer.text)?;
        liyab_core::data::give(&self.other_files(), &path)?;
        self.buffer.saved = self.buffer.text.clone();
        self.buffer.name = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .unwrap_or_else(|| "sketch".into());
        self.buffer.origin = Origin::Sketch(path.clone());
        self.remember_sketch(&path);
        let folder = path
            .parent()
            .map(|folder| folder.display().to_string())
            .unwrap_or_default();
        self.note(format!("Saved as {}.rs, in {folder}.", self.buffer.name));
        self.say(format!(
            "{}.rs is yours now, kept in the folder {}. Ctrl+S saves what you change in it.",
            self.buffer.name,
            Self::folder_name(&path)
        ));
        let now = self.now();
        self.studio.fidget(Pose::Keep, now, 1.8);
        Ok(())
    }

    /// The folder the window of Windows begins in: where the sketch that is open lies,
    /// and the sketchbook for a program that came with Liyab.
    fn folder_to_begin_in(&self) -> PathBuf {
        match &self.buffer.origin {
            Origin::Sketch(path) => path
                .parent()
                .map(|folder| folder.to_path_buf())
                .unwrap_or_else(|| self.paths.sketchbook()),
            _ => self.paths.sketchbook(),
        }
    }

    /// Shows the window of Windows that chooses a file, and does what was chosen in it.
    /// Liyab waits meanwhile, as every program does. A run worked by a script shows it
    /// only when whoever started the run said that it may: see `script_may_show_windows`.
    fn choose_a_file(&mut self, wanted: FileWanted) {
        if self.scripted && !Self::script_may_show_windows() {
            self.note("A script names the file itself, with open-file and save-as. The window of Windows was not shown.");
            return;
        }
        let folder = self.folder_to_begin_in();
        // A folder that is not there yet would send Windows to a place of its own choosing.
        let _ = std::fs::create_dir_all(&folder);
        match wanted {
            FileWanted::Open => {
                if let Some(path) = crate::files::choose_to_open(&folder) {
                    self.open_from(&path);
                }
            }
            FileWanted::SaveAs => {
                let name = format!("{}.rs", self.buffer.name);
                if let Some(path) = crate::files::choose_to_save(&folder, &name) {
                    if let Err(error) = self.save_as(&path) {
                        self.warn(error);
                    }
                }
            }
        }
    }

    /// Whether a run worked by a script may show the window of Windows that chooses a
    /// file. It may only when whoever started the run said so, with
    /// `LIYAB_SCRIPT_MAY_SHOW=files`: that window stands in front of whoever uses the
    /// computer until something answers it. No script of `tools/scripts` is run so.
    /// `tools\files-window.ps1` is, and answers the window itself.
    fn script_may_show_windows() -> bool {
        std::env::var("LIYAB_SCRIPT_MAY_SHOW").is_ok_and(|what| what.eq_ignore_ascii_case("files"))
    }

    /// Opens the folder of the sketch in File Explorer with the sketch marked, or the
    /// sketchbook when what is in the editor came with Liyab and is no file yet.
    pub fn show_where_it_is_kept(&mut self) {
        if self.scripted {
            self.note("A script does not open File Explorer.");
            return;
        }
        let shown = match &self.buffer.origin {
            Origin::Sketch(path) if path.is_file() => crate::files::show_in_its_folder(path),
            _ => {
                let folder = self.paths.sketchbook();
                let _ = std::fs::create_dir_all(&folder);
                crate::files::open_folder(&folder)
            }
        };
        if let Err(error) = shown {
            self.warn(error);
        }
    }

    /// Copy a complete generated exercise to a new file, never into an existing
    /// program's loop. Recheck the board and lesson even after a save prompt.
    pub(crate) fn open_coached_sketch(&mut self, draft: liyab_core::tutor::Practice) {
        if draft.board_id != self.board.id {
            self.note("The board changed. Ask Lia again for this profile.".to_owned());
            return;
        }
        if self.lesson.is_some() {
            self.note("Leave the lesson before opening a practice sketch.".to_owned());
            return;
        }
        if self.asks_first(Pending::Coached(draft.clone())) {
            return;
        }
        let path = self.free_name("lia-practice");
        let write_new = || -> std::io::Result<()> {
            use std::io::Write;
            if let Some(folder) = path.parent() {
                std::fs::create_dir_all(folder)?;
            }
            let mut file = std::fs::File::create_new(&path)?;
            file.write_all(draft.code.as_bytes())?;
            file.sync_all()
        };
        match write_new() {
            Ok(()) => {
                // Opening this exact proposal is the only file switch that can retain
                // its context. Any other file or board resets Ask as usual.
                let previous = self.studio.reply.take().filter(|answer| {
                    answer.can_revise() && answer.practice.as_ref() == Some(&draft)
                });
                self.show_sketch(&path, draft.code);
                self.studio.reply = previous;
                self.note(format!("Created {}.rs. Read it and press Verify before using a board.", self.buffer.name));
                let now = self.now();
                self.studio.fidget(Pose::Paper, now, 2.2);
            }
            Err(problem) => self.note(format!("Could not create a new practice sketch: {problem}")),
        }
    }

    /// A new sketch, as File, New sketch and Ctrl+N make it: the bare frame, with no
    /// program in it yet. The owner asked for that on 15 December 2026, as the Arduino
    /// IDE has it: the blink program had to be taken out before anything was written.
    pub fn new_sketch(&mut self) {
        self.new_sketch_as("frame");
    }

    /// A new sketch in the sketchbook, and what it starts as: `frame`, a place for what
    /// runs once and a place for what runs again and again, with nothing in them yet,
    /// `blink`, the light of the board going on and off, or `hello`, a line to the serial
    /// monitor every second.
    pub fn new_sketch_as(&mut self, kind: &str) {
        if self.asks_first(Pending::New(kind.to_string())) {
            return;
        }
        let board = self.board;
        let from = |id: &str| examples::find(board.family, id).map(|example| example.for_board(board));
        let (text, starts_as) = match kind {
            "hello" => (from("kit-hello"), "It starts as the hello program."),
            "blink" => (examples::first(board), "It starts as the blink program."),
            _ => (
                from("kit-empty"),
                "It is the bare frame: a place for what runs once, and one for what runs again and again.",
            ),
        };
        let (text, starts_as) = match text {
            Some(text) => (text, starts_as),
            // A board the libraries are not written for begins with its own blink.
            None => (
                examples::first(board).unwrap_or_else(|| "// A new sketch.\n".to_string()),
                "It starts as the blink program.",
            ),
        };
        let path = self.free_name("sketch");
        match Self::write_sketch(&path, &text).and_then(|_| self.open_sketch(&path)) {
            Ok(()) => {
                self.note(format!("A new sketch, {}. {starts_as}", self.buffer.name));
                let now = self.now();
                self.studio.fidget(Pose::Note, now, 2.2);
            }
            Err(error) => self.warn(error),
        }
    }

    pub fn choose_board(&mut self, board: &'static Board) {
        if std::ptr::eq(self.board, board) {
            return;
        }
        // A build that is running is for the board that is being left, and so is what
        // the compiler said.
        self.stop_a_build();
        let family_before = self.board.family;
        self.board = board;
        self.settings.board = board.id.to_string();
        self.take_the_port_of_the_board();
        // She holds up the chip that was chosen.
        let now = self.now();
        self.studio.fidget(Pose::Chip, now, 2.2);
        self.forget_the_build();
        // A program that came with Liyab is written again for the pins of the new board.
        if !self.buffer.changed() {
            match self.buffer.origin.clone() {
                Origin::Example(id) => {
                    if examples::find(board.family, &id).is_some() {
                        self.open_example(&id);
                    } else if board.family.key() != family_before.key() {
                        self.open_first_program();
                    }
                }
                Origin::Lesson { lesson, program } => {
                    if let Some(text) =
                        lessons::find(&lesson).and_then(|lesson| lesson.code_for(&program, board))
                    {
                        self.buffer.text = text.clone();
                        self.buffer.saved = text;
                    }
                }
                Origin::Sketch(_) => {}
            }
        }
        if board.can_build() {
            self.say(format!("{}. {}", board.name, board.about));
        } else {
            self.say(format!(
                "{}. {} {}",
                board.name,
                board.standing_sentence(),
                board.lacks
            ));
        }
    }

    // ----- building and uploading -----

    pub fn push(&mut self, tone: Tone, text: impl Into<String>) {
        if tone == Tone::Bad && !self.building() {
            self.studio.caution(self.now());
        }
        self.output.push(OutLine {
            tone,
            text: text.into(),
        });
        // The start of a very long build is let go, so memory does not grow without end.
        if self.output.len() > 6000 {
            self.output.drain(..1000);
        }
    }

    /// Says something of Liyab's own under the editor. A long sentence is broken into
    /// lines, because that tab does not wrap: a line of the compiler's must stay whole.
    pub fn tell(&mut self, tone: Tone, text: impl Into<String>) {
        for line in wrapped(&text.into(), 84) {
            self.push(tone, line);
        }
    }

    /// What stands in the way of a build now, if anything does. The tool that uploads
    /// counts only when an upload is wanted: a program can be checked without it.
    pub fn blocked(&self, for_upload: bool) -> Option<Blocked> {
        let board = self.board;
        if !board.can_build() {
            let short = match board.standing {
                Standing::NoRust => format!("Rust cannot program the {}. The Board tab on the right says why, and what to take instead.", board.name),
                _ => format!("Liyab cannot build for the {} yet. The Board tab on the right says what it still needs.", board.name),
            };
            let mut whole = vec![board.standing_sentence()];
            whole.extend(sentences(board.lacks));
            return Some(Blocked {
                short,
                whole,
                is_the_board: true,
            });
        }
        let need = toolchain::first_missing(board, &self.found, for_upload)?;
        let mut whole = vec![format!("Missing: {}.", need.what), need.detail.clone()];
        if let Some(mend) = &need.mend {
            whole.push(format!("To get it: {mend}"));
        }
        // What Get ready can install, it is asked to; the rest is said with its command.
        let fetchable = !liyab_core::setup::plan(board, &self.found, &self.paths)
            .steps
            .is_empty();
        if fetchable {
            whole.push("Press Get ready in the Tools list on the left, and Liyab fetches it for you.".to_string());
        }
        Some(Blocked {
            short: if fetchable {
                format!(
                    "Missing: {}. Press Get ready in the Tools list on the left, and Liyab fetches it for you.",
                    need.what
                )
            } else {
                format!(
                    "Missing: {}. The Tools list on the left says how to get it.",
                    need.what
                )
            },
            whole,
            is_the_board: false,
        })
    }

    /// Checks the program: builds it for the board. With `then_upload`, puts it on the
    /// board when it builds.
    pub fn verify(&mut self, then_upload: bool) {
        if self.building() {
            return;
        }
        // A board Liyab builds for and cannot write to yet: Upload is Verify there, and what
        // is said after the build names the file and what sends it.
        let then_upload = then_upload && (self.board.can_upload() || !self.board.can_build());
        self.output.clear();
        self.problems.clear();
        self.trouble = None;
        // What the bar was saying was about the sketch before this build: the build
        // has its own to say, from its first second on.
        self.notice = None;
        self.tab = Tab::Output;
        self.workspace.reveal_dock();
        self.studio.debug.playing = false;
        if let Some(blocked) = self.blocked(then_upload) {
            self.studio.caution(self.now());
            self.workspace.focus = false;
            // Nothing the student did is wrong, so this is said in amber and not in red.
            for sentence in &blocked.whole {
                self.tell(Tone::Warn, sentence.clone());
            }
            self.say(blocked.whole.join(" "));
            if blocked.is_the_board {
                self.side = Side::Board;
            } else {
                self.rail = Some(Rail::Tools);
            }
            return;
        }
        // A sketch that still holds a placeholder where the name of a network goes is
        // checked like any other, and not sent: on the board it could never join.
        if then_upload {
            let yours = placeholders::find(&self.buffer.text);
            if !yours.is_empty() {
                self.fill_in_first(&yours);
                return;
            }
        }
        if matches!(self.buffer.origin, Origin::Sketch(_)) && self.buffer.changed() {
            if let Err(error) = self.save() {
                self.warn(error);
            }
        }
        // What was typed into a file beside the sketch goes with it.
        self.data_save();
        let project = match project::write_with(
            &self.paths,
            self.board,
            &self.buffer.project_name(),
            &self.buffer.text,
            &self.other_files(),
            &self.found,
        ) {
            Ok(project) => project,
            Err(error) => {
                self.tell(Tone::Bad, error.clone());
                self.say(error);
                return;
            }
        };
        self.first_build = !project.target_dir.join(self.board.target).is_dir();
        self.tell(
            Tone::Ours,
            format!("Building {} for the {}.", self.buffer.name, self.board.name),
        );
        if self.first_build {
            self.tell(Tone::Ours, "This is the first build for this board, so every crate it needs is built once. That takes minutes. After it, a build takes seconds.");
        }
        match runner::build(&project, &self.found) {
            Ok(job) => {
                self.job = Some(job);
                self.upload_after = then_upload;
                self.doing = "Starting the compiler".to_string();
                self.building_text = self.buffer.text.clone();
                self.react(Cue::Check);
            }
            Err(error) => {
                self.tell(Tone::Bad, error.clone());
                self.say(error);
            }
        }
    }

    /// Says that the sketch still holds placeholders, where they are and what goes
    /// there, and shows the first of them. Nothing failed, so nothing is red.
    fn fill_in_first(&mut self, yours: &[placeholders::Placeholder]) {
        self.studio.caution(self.now());
        let words = placeholders::refusal(yours);
        self.workspace.focus = false;
        self.tell(Tone::Warn, words.clone());
        self.jump_to = Some(yours[0].line);
        self.trouble = Some(Trouble {
            diagnostic: None,
            help: explain::of_text(&words),
            said: Some(words.clone()),
            before: Some(yours[0].line),
        });
        self.side = Side::Lia;
        self.last = Last::Nothing;
        self.say(words);
    }

    pub fn stop(&mut self) {
        if let Some(job) = self.job.take() {
            job.stop();
            self.studio.cancel();
            self.studio.touch(crate::icons::Icon::Stop, self.now());
            self.push(Tone::Warn, "Stopped.");
            self.doing.clear();
            self.last = Last::Nothing;
        }
    }

    /// Takes the news of whatever is running.
    fn hear_job(&mut self) {
        let Some(job) = &self.job else {
            return;
        };
        let kind = job.kind;
        let mut finished: Option<Outcome> = None;
        for event in job.poll() {
            match event {
                Event::Line(line) => {
                    // The tool that uploads is shown without the date on each of its
                    // lines, and without what it says to itself.
                    let line = if kind == Kind::Upload {
                        match upload::tidy(&line) {
                            Some(line) => line,
                            None => continue,
                        }
                    } else {
                        line
                    };
                    let word = line.trim_start();
                    let tone = if word.starts_with("error") {
                        Tone::Bad
                    } else if word.starts_with("warning") {
                        Tone::Warn
                    } else if word.starts_with("Finished") {
                        Tone::Good
                    } else if word.starts_with("Compiling")
                        || word.starts_with("Downloading")
                        || word.starts_with("Downloaded")
                        || word.starts_with("Updating")
                    {
                        Tone::Dim
                    } else {
                        Tone::Plain
                    };
                    if word.starts_with("Compiling")
                        || word.starts_with("Downloading")
                        || word.starts_with('[')
                    {
                        self.doing = word.to_string();
                    }
                    self.push(tone, line);
                }
                Event::Diagnostic(diagnostic) => {
                    let tone = match diagnostic.level {
                        Level::Error => Tone::Bad,
                        Level::Warning => Tone::Warn,
                        Level::Note => Tone::Dim,
                    };
                    // The compiler's own words are shown as it wrote them: learning to
                    // read them is part of learning Rust.
                    for (index, line) in diagnostic.rendered.lines().enumerate() {
                        self.push(
                            if index == 0 { tone } else { Tone::Plain },
                            line.to_string(),
                        );
                    }
                    if diagnostic.level != Level::Note {
                        self.problems.push(diagnostic);
                    }
                }
                Event::Finished(outcome) => finished = Some(outcome),
            }
        }
        if let Some(outcome) = finished {
            self.job = None;
            self.doing.clear();
            match kind {
                Kind::Build => self.build_is_over(outcome),
                Kind::Upload => self.upload_is_over(outcome),
                Kind::Other => {}
            }
        }
    }

    fn build_is_over(&mut self, outcome: Outcome) {
        self.last_at = self.now();
        if outcome.ok {
            self.passed += 1;
            let warnings = self
                .problems
                .iter()
                .filter(|problem| problem.level == Level::Warning)
                .count();
            // What builds and still goes wrong on the board is said now, and not later by a board
            // that stands still.
            let tips = liyab_core::slips::tips::of(&self.building_text, self.board);
            for tip in &tips {
                self.push(Tone::Warn, format!("Lia, about line {}: {}", tip.line, tip.message));
            }
            self.problems.extend(tips.iter().cloned());
            let tipped = tips.first().map(|tip| tip.line);
            if let Some(first) = tips.into_iter().next() {
                self.jump_to = Some(first.line);
                self.trouble = Some(Trouble {
                    help: explain::of(&first),
                    diagnostic: Some(first),
                    said: None,
                    before: None,
                });
                self.side = Side::Lia;
            }
            if !self.upload_after {
                let has_a_tip = self.problems.iter().any(|problem| problem.level == Level::Warning);
                self.react(if has_a_tip { Cue::Tip } else { Cue::Built });
            }
            self.program = outcome.program.clone();
            self.built_text = Some(std::mem::take(&mut self.building_text));
            self.last = Last::Built {
                seconds: outcome.seconds,
                bytes: outcome.flash_bytes,
            };
            let size = outcome
                .flash_bytes
                .map(|bytes| {
                    format!(
                        " It takes {} of the chip's {} of flash.",
                        kilobytes(bytes),
                        megabytes(self.board.flash_bytes as u64)
                    )
                })
                .unwrap_or_default();
            let mut warned = match warnings {
                0 => String::new(),
                1 => " The compiler has one warning: see Problems.".to_string(),
                more => format!(" The compiler has {more} warnings: see Problems."),
            };
            if let Some(line) = tipped {
                warned.push_str(&format!(" But look at line {line} before you upload: Lia says why."));
            }
            self.tell(
                Tone::Good,
                format!("It builds, in {}.{size}{warned}", seconds(outcome.seconds)),
            );
            if self.upload_after {
                self.upload_after = false;
                self.upload_now();
            } else if !self.board.can_upload() {
                if let Some(program) = self.program.clone() {
                    self.say_where_the_program_is(&program);
                }
                self.say(format!(
                    "It builds.{size} Liyab cannot put it on this board itself yet. The Board tab says what does."
                ));
            } else if self.built_with_placeholders() {
                let yours = placeholders::find(&self.buffer.text);
                self.say(format!(
                    "It builds.{size} Before you upload, put the real name of your network and its password on {}: what stands there now is a placeholder.",
                    placeholders::lines(&yours)
                ));
            } else if self.takes_a_file() {
                self.say(format!(
                    "It builds.{size} Press Upload. A board that already runs a program of the Liyab libraries becomes a drive by itself and takes it. If no drive shows up, hold the BOOT button while you plug the board in."
                ));
            } else if self.another_board_is_plugged_in() {
                self.say(format!(
                    "It builds.{size} What is plugged in is not the {}. Choose the board it is at the top, or pick its port there yourself.",
                    self.board.name
                ));
            } else if self.port.is_empty() {
                self.say(format!(
                    "It builds.{size} Plug a board in to put it on the chip."
                ));
            } else {
                self.say(format!(
                    "It builds.{size} Press Upload to put it on the board on {}.",
                    self.port
                ));
            }
        } else {
            self.failed += 1;
            self.react(Cue::Problem);
            self.upload_after = false;
            self.last = Last::BuildFailed;
            let errors: Vec<&Diagnostic> = self
                .problems
                .iter()
                .filter(|problem| problem.level == Level::Error)
                .collect();
            let first = errors
                .iter()
                .find(|error| error.in_sketch)
                .or(errors.first())
                .map(|error| (*error).clone());
            let help = match &first {
                Some(error) => explain::of(error),
                None => {
                    let all: String = self
                        .output
                        .iter()
                        .map(|line| line.text.as_str())
                        .collect::<Vec<_>>()
                        .join("\n");
                    explain::of_text(&all)
                }
            };
            let count = errors.len();
            self.push(
                Tone::Bad,
                if count == 1 {
                    "It does not build: one error.".to_string()
                } else {
                    format!("It does not build: {count} errors.")
                },
            );
            if let Some(error) = &first {
                self.studio.explain_failure(error.code.as_deref(), &error.message);
                if error.in_sketch && error.line > 0 {
                    self.jump_to = Some(error.line);
                }
            }
            self.trouble = Some(Trouble {
                diagnostic: first,
                help,
                said: None,
                before: None,
            });
            self.side = Side::Lia;
            self.workspace.focus = false;
            self.workspace.reveal_dock();
            self.tab = if count > 0 {
                Tab::Problems
            } else {
                Tab::Output
            };
        }
    }

    /// After a build for a board Liyab cannot put a program on: where the program is. For an
    /// STM32 the two files that its tools open are written beside it, and named.
    fn say_where_the_program_is(&mut self, program: &std::path::Path) {
        let wants_a_probe = matches!(self.board.upload, liyab_core::boards::Upload::ProbeRs(_));
        let written = self.board.flash_at().filter(|_| wants_a_probe).map(|at| {
            let flash = (at, at.saturating_add(self.board.flash_bytes));
            liyab_core::flat::write_beside(program, flash)
        });
        let whole = format!("The program that was built: {}", program.display());
        let name = |file: &std::path::Path| {
            file.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
        };
        match written {
            Some(Ok(files)) => {
                let folder = program.parent().map(|folder| folder.display().to_string()).unwrap_or_default();
                self.push(Tone::Ours, format!("The program that was built is in {folder}"));
                self.push(
                    Tone::Ours,
                    format!("  {}  for STM32CubeProgrammer or probe-rs", name(&files.elf)),
                );
                self.push(
                    Tone::Ours,
                    format!(
                        "  {}  the same as one flat piece of {} bytes, for address {:#010x}",
                        name(&files.bin),
                        files.bytes,
                        files.at
                    ),
                );
            }
            Some(Err(error)) => {
                self.push(Tone::Ours, whole);
                self.push(Tone::Warn, error);
            }
            None => self.push(Tone::Ours, whole),
        }
    }

    /// Whether the board takes a program as a file copied onto it, and so needs no port.
    pub fn takes_a_file(&self) -> bool {
        self.board.upload == liyab_core::boards::Upload::Uf2
    }

    /// Takes the port of the board that was just chosen, when that can be told. A port that
    /// can be this board, or that nobody knows the kind of, is kept. One that is known to
    /// be another board is let go of: `ports::likely_for` says which port to take in its
    /// place, and it may say none.
    fn take_the_port_of_the_board(&mut self) {
        let board = self.board.id;
        let keeps = self
            .ports
            .iter()
            .find(|port| port.name == self.port)
            .is_some_and(|port| !ports::is_another_board(port, board));
        if keeps {
            return;
        }
        let name = ports::likely_for(&self.ports, &self.settings.locked_ports, board)
            .map(|port| port.name.clone())
            .unwrap_or_default();
        // What was being listened to is another board's: that ends.
        if self.monitor.as_ref().is_some_and(|monitor| monitor.port != name) {
            self.monitor = None;
        }
        self.port = name;
    }

    /// Whether something is plugged in that is known to be another board than the one that
    /// is chosen, while no port is chosen: the board at the top is then the thing to change.
    fn another_board_is_plugged_in(&self) -> bool {
        self.port.is_empty()
            && self.ports.iter().any(|port| {
                ports::is_another_board(port, self.board.id)
                    && !port.locked_by(&self.settings.locked_ports)
            })
    }

    /// Whether a port is locked: by its name, as it is listed now.
    pub fn is_locked(&self, name: &str) -> bool {
        self.ports
            .iter()
            .any(|port| port.name == name && port.locked_by(&self.settings.locked_ports))
    }

    /// What is said when something would have used a locked port.
    pub(crate) fn locked_words(name: &str) -> String {
        format!("{name} is locked, so Liyab does not open it or send anything to it. The lock is in the list of ports at the top: click the padlock to take it off.")
    }

    /// Locks a port, or takes its lock off. A locked port is never opened, never sent
    /// to, and never chosen: it is for a board that is busy with something else.
    pub fn toggle_port_lock(&mut self, name: &str) {
        let Some(port) = self.ports.iter().find(|port| port.name == name) else {
            return;
        };
        let identity = port.identity();
        if let Some(at) = self.settings.locked_ports.iter().position(|locked| *locked == identity) {
            self.settings.locked_ports.remove(at);
            if self.port.is_empty() {
                self.port = name.to_string();
            }
            self.note(format!("{name} is unlocked. Liyab may use it again."));
        } else {
            self.settings.locked_ports.push(identity);
            if self.monitor.as_ref().is_some_and(|monitor| monitor.port == name) {
                // It was being listened to: that ends now.
                self.monitor = None;
            }
            if self.port == name {
                self.port = ports::likely_for(&self.ports, &self.settings.locked_ports, self.board.id)
                    .map(|port| port.name.clone())
                    .unwrap_or_default();
            }
            self.note(format!("{name} is locked. Liyab will not open it or send a program to it, until you unlock it."));
        }
        // A lock is kept at once, not only when the window closes: it is there to be
        // relied on.
        if !self.scripted {
            let _ = self.settings.save(&self.paths.settings());
        }
    }

    /// Puts the program that was built on the board.
    fn upload_now(&mut self) {
        let Some(program) = self.program.clone() else {
            return;
        };
        if self.is_locked(&self.port) {
            let words = Self::locked_words(&self.port);
            self.upload_failed(words);
            return;
        }
        // A port that is known to be another kind of board is not sent to: the program
        // was built for the board that is chosen, and that is not what is on the port.
        if let Some(port) = self
            .ports
            .iter()
            .find(|port| port.name == self.port && ports::is_another_board(port, self.board.id))
        {
            let words = format!(
                "{} is {}, and that is not the {}. Nothing was sent. Choose the port of the board at the top, or choose the board that is plugged in.",
                port.name, port.what, self.board.name
            );
            self.upload_failed(words);
            return;
        }
        match upload::command(self.board, &program, &self.port, &self.found) {
            Ok((command, written)) => {
                self.push(Tone::Ours, format!("Putting it on the board: {written}"));
                // The port cannot be listened to and written to at once, so the monitor
                // lets go of it before the tool is started, not after: started first,
                // the tool found the port taken on a real board on 14 December 2026.
                // Closing the monitor waits until the port is free: for up to three
                // seconds here, where a monitor that is only put away is given 600 ms,
                // because a tool that finds the port held fails. A monitor that was open
                // is opened again when the upload is over, however it went.
                self.monitor_was_open = self.monitor.is_some();
                self.monitor_again = None;
                if let Some(monitor) = self.monitor.take() {
                    let _ = monitor.close(std::time::Duration::from_secs(3));
                }
                match runner::run(command, Kind::Upload) {
                    Ok(job) => {
                        self.job = Some(job);
                        self.doing = if self.takes_a_file() {
                            "Copying the program onto the board".to_string()
                        } else {
                            format!("Writing to the board on {}", self.port)
                        };
                        self.react(Cue::Send);
                    }
                    Err(error) => {
                        self.listen_again_if_it_was_listening();
                        self.upload_failed(error);
                    }
                }
            }
            Err(error) => self.upload_failed(error),
        }
    }

    /// After an upload, opens the monitor again if it was open before it. The board
    /// restarts, and one that takes a file is gone from the list of ports for a moment,
    /// so it is tried for eight seconds.
    fn listen_again_if_it_was_listening(&mut self) {
        if std::mem::take(&mut self.monitor_was_open) {
            self.monitor_again = Some(self.now() + 8.0);
        }
    }

    fn upload_failed(&mut self, error: String) {
        self.tell(Tone::Bad, error.clone());
        self.react(Cue::Lost);
        self.last = Last::UploadFailed;
        self.last_at = self.now();
        self.trouble = Some(Trouble {
            diagnostic: None,
            help: explain::of_text(&error),
            said: Some(error.clone()),
            before: None,
        });
        self.say(error);
    }

    fn upload_is_over(&mut self, outcome: Outcome) {
        self.last_at = self.now();
        if outcome.ok {
            self.uploads += 1;
            self.react(Cue::Land);
            self.last = Last::Uploaded {
                seconds: outcome.seconds,
            };
            self.tell(
                Tone::Good,
                format!(
                    "Upload finished in {}. Check the board for the result.",
                    seconds(outcome.seconds)
                ),
            );
            if self.monitor_was_open {
                self.listen_again_if_it_was_listening();
                self.say("Upload complete. The serial monitor opens again by itself.".to_string());
            } else {
                self.say(
                    "Upload complete. Open Serial monitor to check what your board says."
                        .to_string(),
                );
            }
        } else {
            self.react(Cue::Lost);
            self.last = Last::UploadFailed;
            let all: String = self
                .output
                .iter()
                .map(|line| line.text.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            self.push(Tone::Bad, "It did not get onto the board.");
            self.trouble = Some(Trouble {
                diagnostic: None,
                help: explain::of_text(&all),
                // When the chip on the port is another, it is said which chip it is.
                said: upload::the_chip_is_another(&all, self.board),
                before: None,
            });
            self.side = Side::Lia;
            // The board still runs what it ran: a monitor that was open listens on.
            self.listen_again_if_it_was_listening();
        }
    }

    // ----- the serial monitor -----

    pub fn open_monitor(&mut self) {
        if self.port.is_empty() {
            self.note("No port is chosen. Plug the board in and pick its port at the top.");
            return;
        }
        if self.is_locked(&self.port) {
            self.note(Self::locked_words(&self.port));
            return;
        }
        match Monitor::open(&self.port, 115_200) {
            Ok(monitor) => {
                self.clear_serial();
                self.monitor = Some(monitor);
                // Headphones on: she listens with the student.
                let now = self.now();
                self.studio.fidget(Pose::Headset, now, 2.6);
            }
            Err(error) => self.warn(error),
        }
    }

    /// Sends the line that is typed in the box of the serial monitor to the board, as the
    /// Send button and the Enter key do, and shows it among what was heard with a mark in
    /// front of it. A sketch takes it with `heard()`.
    pub fn send_typed(&mut self) {
        if self.to_send.is_empty() {
            return;
        }
        if let Some(monitor) = &self.monitor {
            monitor.send(&format!("{}\n", self.to_send));
        }
        self.keep_line(format!("> {}", self.to_send));
        self.to_send.clear();
    }

    /// Opens the monitor again after an upload, when it was open before it. The port of
    /// a board that restarted is not there at once, so it is tried twice a second until
    /// it opens or the time is up. It says nothing when it gives up: the Serial tab still
    /// has its button.
    fn open_the_monitor_again(&mut self) {
        let Some(until) = self.monitor_again else {
            return;
        };
        let now = self.now();
        if self.monitor.is_some() || now > until || self.building() {
            self.monitor_again = None;
            return;
        }
        if now < self.monitor_tried + 0.5 {
            return;
        }
        self.monitor_tried = now;
        if self.port.is_empty() || self.is_locked(&self.port) {
            return;
        }
        // Only a port that is there now is opened: the list is read afresh for it.
        if !ports::list().iter().any(|port| port.name == self.port) {
            return;
        }
        if let Ok(monitor) = Monitor::open(&self.port, 115_200) {
            self.clear_serial();
            self.monitor = Some(monitor);
            self.monitor_again = None;
        }
    }

    fn hear_monitor(&mut self) {
        self.open_the_monitor_again();
        let Some(monitor) = &self.monitor else {
            return;
        };
        let lines = monitor.poll();
        let ended = monitor.has_ended();
        for line in lines {
            self.hear(line);
        }
        if ended {
            self.monitor = None;
            self.note(
                "The board stopped answering: it was unplugged, or something else took its port.",
            );
        }
    }

    // ----- lessons -----

    /// The first lesson that is not done yet.
    pub fn next_lesson(&self) -> Option<&'static Lesson> {
        lessons::all()
            .iter()
            .find(|lesson| !self.settings.is_done(&lesson.id))
    }

    pub fn open_lesson(&mut self, id: &str) {
        self.open_lesson_at(id, 0);
    }

    /// Opens a lesson at one of its steps, counted from nought: Lia opens one at the step that
    /// speaks of what she was asked.
    pub fn open_lesson_at(&mut self, id: &str, step: usize) {
        let Some(lesson) = lessons::find(id) else {
            self.note(format!("There is no lesson called {id}."));
            return;
        };
        if !lesson.fits(self.board.family) {
            self.note(format!(
                "The lesson {} is written for another kind of board than the {}.",
                lesson.title, self.board.name
            ));
            return;
        }
        if self.asks_first(Pending::Lesson(id.to_string(), step)) {
            return;
        }
        // What is in the editor now is kept in mind, and kept: leaving the lesson puts
        // it back. A lesson that is opened from another keeps what that one came from.
        let came_from = match (&self.lesson, &self.buffer.origin) {
            (Some(run), _) => run.came_from.clone(),
            (None, Origin::Example(id)) if id.is_empty() => None,
            (None, origin) => Some(origin.clone()),
        };
        self.lesson = Some(LessonRun {
            lesson,
            step: 0,
            passed_before: 0,
            failed_before: 0,
            uploads_before: 0,
            asks_before: 0,
            looks_before: (0, 0),
            ticked: false,
            picked: None,
            loaded: Vec::new(),
            kept: None,
            came_from,
            chosen_before: HashMap::new(),
        });
        self.open_shelves.insert(lesson.shelf.clone());
        self.side = Side::Lia;
        self.show_step(step);
    }

    /// Leaves the lesson that is open. What was in the editor before it is put back: a
    /// lesson borrows the editor, and gives it back.
    pub fn close_lesson(&mut self) {
        let Some(run) = self.lesson.take() else {
            return;
        };
        self.studio.cancel();
        self.guide.end();
        self.menus.wanted = Some(None);
        self.close_menus_soon = true;
        self.settings.lesson = None;
        let at = format!(
            "You left {} at step {} of {}.",
            run.lesson.title,
            run.step + 1,
            run.lesson.steps.len()
        );
        // The program of the lesson is the lesson's: only when the editor still holds
        // it is there something to put back.
        let holds_the_lesson = matches!(&self.buffer.origin, Origin::Lesson { .. });
        let back = match run.came_from.filter(|_| holds_the_lesson) {
            Some(Origin::Sketch(path)) if path.is_file() => self.open_sketch(&path).ok().map(|_| {
                format!("Your sketch {} is back in the editor.", self.buffer.name)
            }),
            Some(Origin::Example(id)) => {
                self.open_example(&id);
                Some(format!("The example {id} is back in the editor."))
            }
            _ => None,
        };
        let said = match back {
            Some(back) => format!("{at} {back} The lesson is in the list whenever you want it again."),
            None => format!("{at} It is in the list whenever you want it again."),
        };
        self.note(said.clone());
        self.say(said);
        // She waves the lesson off.
        let now = self.now();
        self.studio.gesture(Pose::Wave, now, 1.6);
    }

    /// Goes to a step of the open lesson, counted from nought.
    pub fn show_step(&mut self, step: usize) {
        let Some(run) = &mut self.lesson else {
            return;
        };
        let step = step.min(run.lesson.steps.len() - 1);
        run.step = step;
        run.passed_before = self.passed;
        run.failed_before = self.failed;
        run.uploads_before = self.uploads;
        run.asks_before = self.asks;
        run.looks_before = (self.looking.peeks, self.looking.goes);
        run.chosen_before = self.chosen.clone();
        run.ticked = false;
        run.picked = None;
        let lesson = run.lesson;
        // What the bar was saying belongs to the step before: this one has its own to say.
        self.notice = None;
        // So does a menu that the step before opened to show it, unless this step
        // opens the same one: then it stays as it is, and does not blink.
        let opens = lesson.steps[step]
            .act
            .as_deref()
            .and_then(|act| crate::script::parse(act).ok())
            .unwrap_or_default()
            .into_iter()
            .find_map(|command| match command {
                Command::Menu(name) => crate::menus::Menu::named(name.split(' ').next().unwrap_or("")),
                Command::FileMenu => Some(crate::menus::Menu::File),
                _ => None,
            });
        if self.menus.open.is_some() && self.menus.open != opens {
            self.menus.wanted = Some(None);
        }
        // The menu of the right button, too, belongs to the step that opened it.
        self.close_menus_soon = true;
        // Nor does a small window, or the bar that finds, outlive the step that showed it.
        self.asking = None;
        let finds = lesson.steps[step]
            .act
            .as_deref()
            .and_then(|act| crate::script::parse(act).ok())
            .unwrap_or_default()
            .iter()
            .any(|command| matches!(command, Command::Find(_)));
        if !finds {
            self.find.open = false;
            self.find.query.clear();
            self.find.with.clear();
            self.find.places.clear();
            self.find.in_letters.clear();
        }
        self.settings.lesson = Some((lesson.id.clone(), step));
        self.said_at = self.now();
        // The program of a step is the one it names, or the last one named before it, so
        // a step that is jumped to shows the right program too. It is put in the editor as
        // the lesson has it the first time. After that, going back and forth between its
        // steps leaves what the student wrote.
        if let Some(program) = lesson.program_at(step).map(str::to_string) {
            let origin = Origin::Lesson {
                lesson: lesson.id.clone(),
                program: program.clone(),
            };
            let was_loaded = self
                .lesson
                .as_ref()
                .is_some_and(|run| run.loaded.contains(&program));
            // The student kept this program as a sketch and works in it. A step that lights no
            // lines of the program goes on with that.
            let shown = &lesson.steps[step];
            let goes_on_with_the_copy = shown.focus.is_none()
                && self.lesson.as_ref().and_then(|run| run.kept.as_ref()).is_some_and(|(kept, path)| {
                    *kept == program && self.buffer.origin == Origin::Sketch(path.clone())
                });
            if shown.focus.is_some() {
                self.data_close();
            }
            if (!was_loaded || self.buffer.origin != origin) && !goes_on_with_the_copy {
                if let Some(text) = lesson.code_for(&program, self.board) {
                    self.set_buffer(program.clone(), origin, text);
                    if let Some(run) = &mut self.lesson {
                        if !run.loaded.contains(&program) {
                            run.loaded.push(program);
                        }
                    }
                }
            }
        }
        self.narrate();
        // A wave to start a lesson. After that she holds a hand out to the editor
        // while she says the step, about as long as it takes to read, and ends on a nod.
        let now = self.now();
        if step == 0 {
            self.studio.gesture(Pose::Wave, now, 1.4);
        } else {
            self.studio.fidget(Pose::Point, now, 1.4);
        }
        let words = lesson.steps[step].say.len() as f64;
        self.studio.present(now + (words / 20.0).clamp(4.5, 12.0), true);
        let shown = &lesson.steps[step];
        match shown.show.as_deref() {
            // The tab a step points at is brought to the front. Lia's own panel is never
            // changed by a step: what she says has to stay where it can be read.
            Some("output") => self.open_tab(Tab::Output),
            Some("serial") => self.open_tab(Tab::Serial),
            _ => {}
        }
        // The light goes to the part the step is about. What the step does itself is done
        // by the pointer, a thing at a time, once she has said what is coming.
        let acts = shown
            .act
            .as_deref()
            .and_then(|act| crate::script::parse(act).ok())
            .unwrap_or_default();
        let spoken = crate::voice::seconds(&format!("{}/{}", lesson.id, step))
            .map_or(words / 20.0, f64::from);
        // A step that names no part of the window still has something to look at: the
        // lines it lights, or the program it has just put in the editor.
        let lights = match (shown.show.as_deref(), shown.focus) {
            (Some(part), _) => Some(part),
            (None, Some(_)) => Some("lines"),
            (None, None) if shown.code.is_some() => Some("editor"),
            (None, None) => None,
        };
        self.guide
            .begin(lights, acts, shown.key.as_deref(), spoken, now);
    }

    /// Whether what the step asks the student to do has been done.
    pub fn task_done(&self) -> bool {
        let Some(run) = &self.lesson else {
            return false;
        };
        if run.ticked {
            return true;
        }
        match run.current().checked_by() {
            None => true,
            Some(Check::Builds) => self.passed > run.passed_before,
            Some(Check::Fails) => self.failed > run.failed_before,
            Some(Check::Uploaded) => self.uploads > run.uploads_before,
            Some(Check::Has(text)) => squeezed(&self.buffer.text).contains(&squeezed(&text)),
            // What was built last has the change in it: made, and seen to build.
            Some(Check::Built(text)) => self
                .built_text
                .as_deref()
                .is_some_and(|built| squeezed(built).contains(&squeezed(&text))),
            Some(Check::Did(what)) => self.did(&what, run.asks_before, run.looks_before),
        }
    }

    /// Whether the student has done a thing in the window that a step asked for: a list
    /// opened, a tab brought forward, the simulator stepped as far as an operation, a
    /// question put to Lia, a word looked into or a definition gone to since the step
    /// was shown.
    fn did(&self, what: &str, asks_before: u32, looks_before: (u32, u32)) -> bool {
        let (doing, rest) = what.split_once(' ').unwrap_or((what, ""));
        match doing {
            "rail" => self.rail.is_some() && self.rail == Rail::named(rest),
            "tab" => {
                let wanted = match rest {
                    "problems" => Tab::Problems,
                    "serial" => Tab::Serial,
                    "debug" => Tab::Debug,
                    _ => Tab::Output,
                };
                self.workspace.dock_open && self.tab == wanted
            }
            "side" => {
                let wanted = match rest {
                    "board" => Side::Board,
                    "ask" => Side::Ask,
                    _ => Side::Lia,
                };
                self.side == wanted
            }
            "stepped" => {
                let far = rest.parse::<usize>().unwrap_or(usize::MAX);
                self.tab == Tab::Debug && self.studio.debug.index >= far
            }
            "asked" => self.asks > asks_before,
            "peeked" => self.looking.peeks > looks_before.0,
            "went" => self.looking.goes > looks_before.1,
            // A menu at the top is open, by its name.
            "menu" => self.menus.open.is_some() && self.menus.open == crate::menus::Menu::named(rest),
            // A line of a menu was done since the step was shown, by its name: with a
            // click, with its keys, or from the menu of the right button.
            "chose" => {
                let before = self
                    .lesson
                    .as_ref()
                    .and_then(|run| run.chosen_before.get(rest).copied())
                    .unwrap_or(0);
                self.chosen.get(rest).copied().unwrap_or(0) > before
            }
            // A line is marked for the simulator to stop at: any line, or the one named.
            "stops" => match rest.parse::<usize>() {
                Ok(line) => self.studio.debug.stops.contains(&line),
                Err(_) => !self.studio.debug.stops.is_empty(),
            },
            _ => false,
        }
    }

    /// Whether the step lets the student go on: its task done and its question answered.
    pub fn may_go_on(&self) -> bool {
        let Some(run) = &self.lesson else {
            return false;
        };
        let answered = run
            .current()
            .quiz
            .as_ref()
            .is_none_or(|quiz| run.picked == Some(quiz.right));
        self.task_done() && answered
    }

    pub fn next_step(&mut self) {
        let Some(run) = &self.lesson else {
            return;
        };
        if run.is_last() {
            let id = run.lesson.id.clone();
            let title = run.lesson.title.clone();
            self.settings.mark_done(&id);
            self.lesson = None;
            self.guide.end();
            self.settings.lesson = None;
            let then = match lessons::after(&id) {
                Some(next) => format!("You finished {title}. The next lesson is {}.", next.title),
                None => format!(
                    "You finished {title}. That was the last lesson that is written so far."
                ),
            };
            self.say(then);
            self.react(Cue::Finish);
            self.last_at = self.now();
        } else {
            let step = run.step + 1;
            self.show_step(step);
        }
    }

    pub fn back_step(&mut self) {
        if let Some(run) = &self.lesson {
            let step = run.step.saturating_sub(1);
            self.show_step(step);
        }
    }

    pub fn answer(&mut self, choice: usize) {
        self.workspace.reveal_answer = true;
        if let Some(run) = &mut self.lesson {
            run.picked = Some(choice);
            let right = run
                .current()
                .quiz
                .as_ref()
                .is_some_and(|q| q.right == choice);
            let now = self.started.elapsed().as_secs_f64();
            if !right {
                // Not that one. She looks at the code again, as the student should.
                self.studio.fidget(Pose::Nope, now, 2.2);
                self.studio.peek(now + 3.0);
            } else if !self.studio.nod() {
                // A nod if her hand is out to the editor. Otherwise she turns and claps.
                self.studio.gesture(Pose::Clap, now, 2.2);
            }
            self.said_at = now;
        }
    }

    // ----- Lia -----

    pub(crate) fn start_fresh(&mut self) {
        self.pondering = None;
        self.studio.cancel();
        self.studio.reply = None;
        self.studio.asked.clear();
        self.studio.reset_caption();
        self.chat_at = None;
    }

    /// Inspect the current buffer, without opening a port or changing its contents.
    pub fn ask_lia(&mut self, question: &str) {
        use liyab_core::tutor::{self, Context};
        let text = question.trim();
        if text.is_empty() {
            return;
        }
        self.asks += 1;
        self.chat_page.open = false;
        // The box of Ask is for typing in, and nothing is ever typed into it for the
        // student. It used to be filled with whatever was asked, a button's question too,
        // and that had to be rubbed out before the next question could be typed: "it is a
        // pain to remove", the owner, 14 December 2026. What was asked is kept beside its
        // answer instead, and the box is empty for the next question.
        self.studio.asked = text.chars().take(240).collect();
        self.studio.question.clear();
        let current = self
            .trouble
            .as_ref()
            .filter(|_| self.building_text == self.buffer.text);
        let step_answer = if self.debug_visible()
            && matches!(
                text.to_ascii_lowercase().trim_end_matches('?'),
                "explain this step" | "explain step" | "what happens next"
            ) {
            let dbg = &self.studio.debug;
            tutor::explain_step(&dbg.trace, dbg.index, self.board)
        } else {
            None
        };
        if let Some(reply) = step_answer {
            self.pondering = None;
            self.give_an_answer(reply);
            return;
        }
        // What she looks at is as it was when the question was asked, whatever is typed meanwhile.
        let question = self.studio.asked.clone();
        let source = self.buffer.text.clone();
        let help = current.and_then(|trouble| trouble.help.clone());
        let problem = current.and_then(|trouble| trouble.diagnostic.clone());
        let lesson = self.lesson.as_ref().map(|run| (run.lesson, run.step));
        let board = self.board;
        let last = self.studio.reply.take();
        let (send, answer) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let context = Context {
                board,
                source: &source,
                help: help.as_ref(),
                problem: problem.as_ref(),
                lesson,
            };
            // Nobody waits for it any more when another question was asked meanwhile.
            let _ = send.send(tutor::ask_next(&question, context, last.as_ref()));
        });
        self.pondering = Some(Pondering { answer });
        self.side = Side::Ask;
        self.studio.cancel();
        self.studio.reset_caption();
        self.studio.ponder(self.now());
    }

    /// Takes the answer that was worked out beside the window, as soon as it is there.
    fn hear_answer(&mut self, ctx: &egui::Context) {
        use std::sync::mpsc::TryRecvError;
        let Some(pondering) = &self.pondering else {
            return;
        };
        let reply = match pondering.answer.try_recv() {
            Ok(reply) => reply,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(16));
                return;
            }
            // Working it out went wrong. The window lives, and she says so.
            Err(TryRecvError::Disconnected) => liyab_core::tutor::lost_the_thread(),
        };
        self.pondering = None;
        // A lesson was opened meanwhile, or another sketch: nobody wants to hear it any more.
        if !self.studio.ponders() {
            self.studio.asked.clear();
            return;
        }
        // What she had no note for is written down on this computer, and nowhere else,
        // so that whoever looks after her notes can see what is missing.
        if reply.manner == liyab_core::answers::Manner::Unknown && !self.scripted && self.settings.keep_chats {
            self.keep_unanswered();
        }
        self.give_an_answer(reply);
    }

    /// None of the things she offered was meant: she has no note on it, and the question is
    /// written down like any other she could not answer.
    pub(crate) fn none_of_these(&mut self) {
        if !self.scripted && self.settings.keep_chats {
            self.keep_unanswered();
        }
        // The question stays one chat: what was offered is written down as not what was asked.
        let at = self.chat_at;
        if let Some(at) = at {
            let _ = self.chats.mark(at, Some(false));
        }
        self.say_the_answer(liyab_core::tutor::none_of_these());
        self.chat_at = at;
    }

    /// She thinks for a moment, and then says it: in her voice when the sound is on, and with
    /// movements that suit what it is about. The time it took to work it out counts as thinking. A run
    /// worked by a script hears nothing, and waits only as long as the script says.
    fn give_an_answer(&mut self, reply: liyab_core::tutor::Answer) {
        self.say_the_answer(reply);
        self.keep_said();
    }

    fn say_the_answer(&mut self, reply: liyab_core::tutor::Answer) {
        let now = self.now();
        // Round 25: of a guess she says that it is one. The words of the note itself are heard on a press.
        let spoken = if reply.guess { Some("ask/best-guess".to_string()) } else { reply.voice.clone() };
        let manner = if reply.guess { liyab_core::answers::Manner::Choose } else { reply.manner };
        let recorded = spoken.filter(|key| crate::voice::seconds(key).is_some());
        let seconds = recorded
            .as_deref()
            .and_then(crate::voice::seconds)
            .map_or((reply.text.len() as f64 / 16.0).clamp(3.0, 14.0), f64::from);
        let heard = !self.settings.muted && !self.scripted;
        let thinks_for = if self.settings.reduced_motion {
            0.0
        } else if self.scripted {
            self.thinks_for
        } else {
            THINKS_FOR
        };
        self.side = Side::Ask;
        if !self.studio.ponders() {
            self.studio.cancel();
        }
        self.studio.reset_caption();
        self.studio
            .answer(manner, recorded.filter(|_| heard), seconds, thinks_for, now);
        self.studio.reply = Some(reply);
    }

    /// Looks inside a word of the sketch where it first stands, for a script or a
    /// lesson that names the word. The editor does it when it is next drawn.
    pub fn look_for(&mut self, word: &str, go: bool) {
        // From the line the cursor is on, and from the top when it is not below that.
        let text = &self.buffer.text;
        let from = self
            .workspace
            .caret
            .map(|(line, _)| {
                text.split_inclusive('\n')
                    .take(line.saturating_sub(1))
                    .map(str::len)
                    .sum::<usize>()
            })
            .unwrap_or(0)
            .min(text.len());
        let place = liyab_core::peek::first_place(&text[from..], word)
            .map(|at| from + at)
            .or_else(|| liyab_core::peek::first_place(text, word));
        match place {
            Some(byte) => self.looking.wanted = Some(crate::ui_peek::Wanted::At { byte, go }),
            None => self.note(format!("{word} is not a word of this sketch.")),
        }
    }

    /// Adds the question that was just asked to the list of those she had no note for:
    /// `unanswered.txt` in Liyab's home. The list is kept short enough to read: when it
    /// passes two hundred questions the oldest go.
    fn keep_unanswered(&self) {
        let file = self.paths.home.join("unanswered.txt");
        let lines: Vec<String> = std::fs::read_to_string(&file)
            .map(|text| text.lines().map(str::to_string).collect())
            .unwrap_or_default();
        if let Some(lines) = with_the_question(lines, &self.studio.asked) {
            // Nothing depends on this list: if it cannot be written, nothing is said.
            let _ = std::fs::write(&file, lines.join("\n") + "\n");
        }
    }

    pub fn say(&mut self, text: String) {
        self.studio.reset_caption();
        self.said = text;
        self.said_at = self.now();
    }

    pub fn note(&mut self, text: impl Into<String>) {
        self.notice = Some((text.into(), self.now()));
    }

    pub fn warn(&mut self, text: impl Into<String>) {
        self.studio.caution(self.now());
        self.note(text);
    }

    /// How Lia feels now.
    pub fn mood(&self) -> Mood {
        if self.building() {
            return Mood::Thinking;
        }
        let fresh = self.now() - self.last_at < 6.0;
        if let Some(run) = &self.lesson {
            if let (Some(quiz), Some(picked)) = (&run.current().quiz, run.picked) {
                return if picked == quiz.right {
                    Mood::Glad
                } else {
                    Mood::Worried
                };
            }
        }
        match self.last {
            Last::BuildFailed | Last::UploadFailed if self.trouble.is_some() => Mood::Worried,
            Last::Built { .. } | Last::Uploaded { .. } if fresh => Mood::Glad,
            _ => Mood::Calm,
        }
    }

    /// Where what the student is doing asks Lia to attend, at the workbench.
    pub fn attention(&self) -> Want {
        let now = self.now();
        if self.building() {
            // A build or an upload is running. She watches it.
            return Want::Look;
        }
        let voice = &self.studio.voice;
        let narrating =
            self.lesson.is_some() && voice.active() && !voice.paused() && voice.key.contains('/');
        if narrating || self.studio.presenting(now) {
            return Want::Present;
        }
        let dbg = &self.studio.debug;
        let stepping = dbg.playing || now - dbg.stepped < 4.0;
        if self.debug_visible() && !dbg.trace.frames.is_empty() && stepping {
            return Want::Look;
        }
        if self.studio.typing(now) {
            return Want::Look;
        }
        Want::Front
    }

    /// Whether her mouth is moving: for a moment after she starts to say something.
    pub fn talking(&self) -> bool {
        let length = match &self.lesson {
            Some(run) => run.current().say.len(),
            None => self.said.len(),
        };
        let for_seconds = (length as f64 / 60.0).clamp(0.8, 3.5);
        self.now() - self.said_at < for_seconds
    }

    /// Whether the sketch that was just built still holds a placeholder, on a board that
    /// Liyab can send it to.
    fn built_with_placeholders(&self) -> bool {
        self.board.can_upload() && !placeholders::find(&self.buffer.text).is_empty()
    }

    /// The one thing to do next, for the bar at the bottom, and how it is colored.
    pub fn hint(&self) -> (String, Tone) {
        if let Some((text, at)) = &self.notice {
            if self.now() - at < 7.0 {
                return (text.clone(), Tone::Ours);
            }
        }
        if let Some(job) = &self.job {
            let what = if job.kind == Kind::Upload {
                "Writing to the board"
            } else {
                "Building"
            };
            let first = if self.first_build && job.kind == Kind::Build {
                " The first build for a board takes minutes; after it, seconds."
            } else {
                ""
            };
            return (
                format!("{what}: {}.{first}", seconds(job.seconds())),
                Tone::Plain,
            );
        }
        if let Some(blocked) = self.blocked(false) {
            return (blocked.short, Tone::Warn);
        }
        // An upload was asked for with a placeholder still in the sketch.
        if let Some(line) = self.trouble.as_ref().and_then(|trouble| trouble.before) {
            if !placeholders::find(&self.buffer.text).is_empty() {
                return (
                    format!("Nothing was sent. Put the real name and password of your network in, from line {line}, then press Upload (Ctrl+U)."),
                    Tone::Warn,
                );
            }
        }
        match &self.last {
            Last::BuildFailed => {
                let errors = self
                    .problems
                    .iter()
                    .filter(|problem| problem.level == Level::Error)
                    .count();
                let place = self
                    .trouble
                    .as_ref()
                    .and_then(|trouble| trouble.diagnostic.as_ref())
                    .filter(|error| error.in_sketch && error.line > 0);
                return match (errors, place) {
                    (1, Some(error)) => (format!("One error, on line {}. Lia explains it on the right.", error.line), Tone::Bad),
                    // The linker, or cargo: it said "1 errors. Start with the first".
                    (1, None) => ("One error, and not in a line of the sketch. Lia explains it on the right.".to_string(), Tone::Bad),
                    (0, _) => ("The build failed before it reached your program. The Output tab says why.".to_string(), Tone::Bad),
                    (count, _) => (format!("{count} errors. Start with the first: the others often follow from it."), Tone::Bad),
                };
            }
            Last::UploadFailed => {
                return (
                    "The program did not get onto the board. Lia says what to check.".to_string(),
                    Tone::Bad,
                )
            }
            _ => {}
        }
        if let Some(run) = &self.lesson {
            let step = run.current();
            if let Some(task) = &step.task {
                if !self.task_done() {
                    return (task.clone(), Tone::Ours);
                }
            }
            if step.quiz.is_some() && !self.may_go_on() {
                return ("Answer Lia's question to go on.".to_string(), Tone::Ours);
            }
            return (
                format!(
                    "Step {} of {}. Read what Lia says, then press Next.",
                    run.step + 1,
                    run.lesson.steps.len()
                ),
                Tone::Plain,
            );
        }
        match &self.last {
            Last::Built { .. } if !self.board.can_upload() => ("It builds. Liyab cannot put it on this board itself yet: the Board tab says what does.".to_string(), Tone::Good),
            Last::Built { .. } if self.takes_a_file() => ("It builds. Press Upload (Ctrl+U). If no drive shows up, hold BOOT while you plug the board in.".to_string(), Tone::Good),
            Last::Built { .. } if self.built_with_placeholders() => (format!("It builds. Before you upload, put the real name and password of your network on {}.", placeholders::lines(&placeholders::find(&self.buffer.text))), Tone::Good),
            Last::Built { .. } if self.another_board_is_plugged_in() => (format!("It builds. What is plugged in is not the {}: choose its board at the top, or its port.", self.board.name), Tone::Good),
            Last::Built { .. } if self.port.is_empty() => ("It builds. Plug the board in with a USB cable to put the program on it.".to_string(), Tone::Good),
            Last::Built { .. } => (format!("It builds. Press Upload (Ctrl+U) to put it on the board on {}.", self.port), Tone::Good),
            Last::Uploaded { .. } if self.monitor.is_some() => ("It is on the board. The serial monitor is listening to it again.".to_string(), Tone::Good),
            // The board is restarting, and its port may be gone for a moment.
            Last::Uploaded { .. } if self.monitor_again.is_some() => ("It is on the board. The serial monitor opens again by itself.".to_string(), Tone::Good),
            Last::Uploaded { .. } => ("It is on the board. Open the Serial tab to read what the chip says.".to_string(), Tone::Good),
            _ => ("Press Verify (Ctrl+R) to check this program. It builds the program without touching the board.".to_string(), Tone::Plain),
        }
    }

    // ----- a run worked by a script -----

    fn run_script(&mut self, ctx: &egui::Context) {
        // A script types as a person does: a key at a time, and Lia sees each one.
        if self.now() >= self.next_key {
            if let Some(key) = self.keys_to_type.pop_front() {
                self.buffer.text.push(key);
                self.next_key = self.now() + 0.07;
                let now = self.now();
                self.studio.typed(now);
                ctx.request_repaint();
            }
        }
        if self.script.is_empty() && !self.quitting {
            return;
        }
        while !self.quitting {
            match picture_asked_for(self.shots.len(), self.shot_asked, self.now()) {
                Picture::Go => {}
                Picture::Wait => break,
                Picture::Lost => {
                    // Said on the way out, as a wrong `expect` is: a run that is a
                    // picture short must not look like a whole one.
                    for path in self.shots.drain(..) {
                        println!(
                            "shot {}\n  did not come within {PICTURE_PATIENCE} seconds.",
                            path.display()
                        );
                    }
                    SCRIPT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                    self.script.clear();
                    self.quitting = true;
                    break;
                }
            }
            // The formatter runs on a worker. Its result is applied by the editor
            // at draw time. Wait for both, not a guess at how long rustfmt will take.
            // The normal 20 second timeout still applies. The next expect checks
            // whether the command succeeded, including any message left on the bar.
            if self.now() < self.waiting_until
                || (self.waiting_for_build && self.building())
                || (self.waiting_for_ready && self.getting_ready())
                || (self.waiting_for_format && (self.tidying.is_some() || !self.edits.is_empty()))
                || self.pondering.is_some()
            {
                break;
            }
            self.waiting_for_build = false;
            self.waiting_for_ready = false;
            self.waiting_for_format = false;
            let Some(command) = self.script.pop_front() else {
                break;
            };
            self.carry_out(ctx, command);
        }
        ctx.request_repaint();
    }

    /// Does a thing a step of a lesson does itself. It is not a line of a script: a
    /// script that is waiting while it happens goes on waiting for as long as it meant
    /// to. Before build 13 a lesson that pointed or pressed cut such a wait short, and
    /// a picture was taken sooner than its script said.
    pub(crate) fn carry_out_for_a_lesson(&mut self, ctx: &egui::Context, command: Command) {
        let waiting = self.waiting_until;
        self.carry_out(ctx, command);
        self.waiting_until = self.waiting_until.max(waiting);
    }

    /// Does one thing as a user would do it: what a script asks for, and what a step
    /// of a lesson does itself.
    pub fn carry_out(&mut self, ctx: &egui::Context, command: Command) {
        match command {
            Command::Wait(seconds) => self.waiting_until = self.now() + seconds as f64,
            Command::Board(id) => match boards::find(&id) {
                Some(board) => self.choose_board(board),
                None => eprintln!("script: there is no board called {id}"),
            },
            Command::Example(id) => self.show_example(&id),
            Command::Lesson(id) => self.open_lesson(&id),
            Command::Step(number) => self.show_step(number.saturating_sub(1)),
            Command::Next => self.next_step(),
            Command::Back => self.back_step(),
            Command::Answer(choice) => self.answer(choice.saturating_sub(1)),
            Command::Rail(name) => self.rail = Rail::named(&name),
            Command::Tab(name) => {
                let tab = match name.as_str() {
                    "problems" => Tab::Problems,
                    "serial" => Tab::Serial,
                    "debug" => Tab::Debug,
                    _ => Tab::Output,
                };
                if tab == Tab::Debug {
                    // The simulator is brought forward as it stands: started when it
                    // has not run this sketch yet, and left alone while it is showing,
                    // so that a step of a lesson does not stop what the student began.
                    if !self.debug_visible() {
                        self.open_tab(Tab::Debug);
                    }
                } else {
                    self.workspace.reveal_dock();
                    self.tab = tab;
                }
            }
            Command::Focus => self.toggle_focus(),
            Command::Closing(at) => self.begin_leaving(ctx, Some(at)),
            Command::Tuck(share) => self.tuck = Some(Tuck::Held(share)),
            Command::Fullscreen => {
                let on = !self.full_screen;
                self.set_full_screen(ctx, on);
            }
            Command::Zoom(how) => match how.as_str() {
                "in" => self.zoom_by(0.1),
                "out" => self.zoom_by(-0.1),
                "reset" => self.zoom_to(1.0),
                "fit" => self.workspace.fit_zoom = true,
                percent => match percent.trim_end_matches('%').trim().parse::<f32>() {
                    Ok(percent) => self.zoom_to(percent / 100.0),
                    Err(_) => eprintln!("script: zoom is in, out, reset, fit or a number of hundredths, not `{how}`"),
                },
            },
            Command::Drag(which, size) => {
                let size = (size > 0.0).then_some(size);
                match which.as_str() {
                    "list" => self.settings.list_width = size,
                    "lia" => self.settings.lia_width = size,
                    "output" => self.settings.output_height = size,
                    _ => eprintln!("script: drag moves the border of list, lia or output, not `{which}`"),
                }
            }
            Command::Pose(name) => {
                match Pose::ALL.into_iter().find(|pose| format!("{pose:?}").eq_ignore_ascii_case(&name)) {
                    Some(pose) => self.studio.gesture(pose, self.now(), 2.4),
                    None => eprintln!("script: Lia has no pose called `{name}`"),
                }
            }
            Command::Dock => self.toggle_dock(),
            // The box of the list that is open: the lessons, or the examples.
            Command::Filter(filter) => match self.rail {
                Some(Rail::Examples) => self.example_filter = filter,
                _ => self.workspace.lesson_filter = filter,
            },
            Command::Side(name) => {
                self.side = match name.as_str() {
                    "board" => Side::Board,
                    "ask" => Side::Ask,
                    _ => Side::Lia,
                }
            }
            Command::Ask(question) => self.ask_lia(&question),
            Command::Library(name) => {
                if let Some(index) = project::LIBRARIES.iter().position(|lib| lib.name == name)
                {
                    self.rail = Some(Rail::Libraries);
                    self.toggle_lib(index);
                } else if let Some(index) = project::KIT_LIBRARIES
                    .iter()
                    .position(|library| library.word == name || library.name == name)
                {
                    // A Liyab library is not added: its card is opened, as a click does.
                    self.show_kit_library(index);
                    self.studio.bring_kit_into_view = true;
                } else if let Some(shelf) = Shelf::named(&name) {
                    self.rail = Some(Rail::Libraries);
                    self.studio.shelf = shelf;
                } else {
                    eprintln!("script: unknown library {name}");
                    SCRIPT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                    self.quitting = true;
                }
            }
            Command::Debug => self.start_debug(),
            Command::Advance(count) => self.debug_step(count.min(256) as isize),
            Command::Boot => self.debug_press(),
            Command::Think(seconds) => self.thinks_for = seconds.clamp(0.0, 5.0) as f64,
            // The editor does these when it is next drawn: what follows waits for that.
            Command::Peek(word) => {
                self.look_for(&word, false);
                self.waiting_until = self.now() + 0.25;
            }
            Command::Definition(word) => {
                self.look_for(&word, true);
                self.waiting_until = self.now() + 0.25;
            }
            Command::PeekClose => {
                self.close_peek();
            }
            // The pointer of the mouse, worked by a script. The editor finds where the
            // word is when it is next drawn, and the pointer is there the frame after.
            Command::PointLia(place) => {
                // Use the last drawn control. A missing/hidden target must fail
                // closed, never click the previous position or a desktop window.
                self.pointer_at = None;
                if let Some(at) = self.places.get(place).filter(|_| self.scripted) {
                    self.pointer_at = Some(at.center());
                    self.pointer_frames.push_back((vec![egui::Event::PointerMoved(at.center())], false));
                    self.waiting_until = self.now() + 0.3;
                } else if self.scripted {
                    println!("script: {place} is not visible");
                    SCRIPT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                    self.script.clear();
                    self.quitting = true;
                }
            }
            Command::Point(word) => {
                if word == "away" {
                    self.pointer_at = None;
                    self.pointer_frames.push_back((vec![egui::Event::PointerGone], false));
                } else {
                    self.looking.point_at = Some(word);
                }
                self.waiting_until = self.now() + 0.3;
            }
            Command::Click(how) => match self.pointer_at {
                Some(pos) => {
                    let (button, ctrl) = match how.as_str() {
                        "right" => (egui::PointerButton::Secondary, false),
                        "ctrl" => (egui::PointerButton::Primary, true),
                        _ => (egui::PointerButton::Primary, false),
                    };
                    let modifiers = if ctrl { egui::Modifiers::COMMAND | egui::Modifiers::CTRL } else { egui::Modifiers::NONE };
                    // Down in one frame and up in the next, where it went down.
                    for pressed in [true, false] {
                        self.pointer_frames.push_back((
                            vec![egui::Event::PointerButton { pos, button, pressed, modifiers }],
                            ctrl,
                        ));
                    }
                    self.waiting_until = self.now() + 0.3;
                }
                None => {
                    println!("script: `click` needs the pointer on a word first: point WORD");
                    SCRIPT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                    self.script.clear();
                    self.quitting = true;
                }
            },
            Command::GoBack => {
                self.go_back();
                self.waiting_until = self.now() + 0.25;
            }
            // Play runs on from where the simulator is, and the same again pauses it.
            Command::Play => {
                if self.debug_visible() {
                    self.studio.debug.playing = !self.studio.debug.playing;
                } else {
                    self.note("The simulator is not open, so there is nothing to play.");
                }
            }
            Command::Over => self.debug_over(),
            Command::Out => self.debug_out(),
            Command::Intro => self.open_intro(true),
            Command::Opening(at) => self.hold_intro(at),
            Command::LandingPreview => self.preview_landing(),
            Command::Camera => self.studio.close_camera = !self.studio.close_camera,
            Command::View(place) => self.choose_view(place),
            Command::Story(story) => self.studio.start_story(story, self.now()),
            Command::Turn(stop) => self.studio.turn.set(stop.min(24) as f32 / 24.0, self.now()),
            Command::Gesture => {
                self.studio.gesture(Pose::Heart, self.now(), 2.0);
            }
            Command::Verify => self.verify(false),
            Command::WaitBuild => self.waiting_for_build = true,
            Command::GetReady => self.get_ready(),
            Command::WaitReady => self.waiting_for_ready = true,
            Command::WaitFormat => self.waiting_for_format = true,
            Command::Replace(old, new) => {
                // `\n` in a script is the end of a line.
                let new = new.replace("\\n", "\n");
                if self.buffer.text.contains(&old) {
                    self.buffer.text = self.buffer.text.replacen(&old, &new, 1);
                } else {
                    eprintln!("script: the editor has no `{old}` to replace");
                }
            }
            Command::Type(text) => self.keys_to_type.extend(text.chars()),
            Command::Goto(line) => self.jump_to = Some(line),
            // The File menu. A script names its files itself, and never sees the window
            // of Windows that a person chooses them in.
            Command::FileMenu => {
                use crate::menus::Menu;
                self.menus.wanted = Some(if self.menus.open == Some(Menu::File) {
                    None
                } else {
                    Some((Menu::File, None))
                });
            }
            // A menu at the top, by its name, and the list beside one of its lines.
            Command::Menu(name) => {
                let mut words = name.split_whitespace();
                let first = words.next().unwrap_or("none");
                match crate::menus::Menu::named(first) {
                    Some(menu) => {
                        let beside = words
                            .next()
                            .and_then(|list| menu.cascades().iter().copied().find(|name| *name == list));
                        self.menus.wanted = Some(Some((menu, beside)));
                    }
                    None if first == "none" => {
                        self.menus.wanted = Some(None);
                        self.close_menus_soon = true;
                    }
                    None => {
                        println!("script: there is no menu called `{first}`. The menus are file, edit, sketch, tools and help.");
                        SCRIPT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                        self.script.clear();
                        self.quitting = true;
                    }
                }
                self.waiting_until = self.now() + 0.2;
            }
            // What a line of a menu does, by its name. The editor does what is done to
            // its text when it is next drawn: what follows waits for that.
            Command::Do(key) => {
                let done = match key.as_str() {
                    "replace-one" => {
                        self.replace_one();
                        true
                    }
                    "replace-all" => {
                        self.replace_everywhere();
                        true
                    }
                    "find-close" => {
                        self.close_find(ctx);
                        true
                    }
                    // The button of the card about an error that makes the change Lia or
                    // the compiler proposes.
                    "fix" => {
                        self.put_the_fix_in();
                        true
                    }
                    "answer-fresh" => {
                        self.start_fresh();
                        true
                    }
                    // The page of the chats, and what its buttons do.
                    "chats" => {
                        self.open_chats();
                        true
                    }
                    "chats-back" => std::mem::replace(&mut self.chat_page.open, false),
                    "chats-on-disk" => {
                        self.chats = liyab_core::chats::Chats::open(self.paths.home.join(CHATS_FILE));
                        true
                    }
                    "chats-open-first" | "chats-delete-first" => match self.chats.all().last().map(|said| said.at) {
                        Some(at) if key == "chats-open-first" => {
                            self.open_said(at);
                            true
                        }
                        Some(at) => {
                            self.delete_chat(at);
                            true
                        }
                        None => false,
                    },
                    "chats-undo" => {
                        self.bring_chat_back();
                        true
                    }
                    "chats-delete-all" => {
                        self.delete_all_chats();
                        true
                    }
                    "chats-copy" => {
                        self.save_chats();
                        true
                    }
                    "chats-earlier" => self.step_through_chats(false),
                    "chats-later" => self.step_through_chats(true),
                    "answer-helped" | "answer-not-this" => {
                        self.mark_chat(key == "answer-helped");
                        self.chat_at.is_some()
                    }
                    "answer-sketch" => match self.studio.reply.as_ref().and_then(|r| r.practice.clone()) {
                        Some(draft) => {
                            self.open_coached_sketch(draft);
                            true
                        }
                        None => false,
                    },
                    "answer-put" => match self.studio.reply.clone() {
                        Some(reply) if reply.put && !reply.more.trim().is_empty() => {
                            self.put_lines_in(reply.more.trim_matches('\n'));
                            true
                        }
                        Some(reply) => match reply.kit.filter(|_| reply.title.ends_with("a Liyab library")) {
                            Some(index) => {
                                self.put_lines_in(project::KIT_LIBRARIES[index].sample);
                                true
                            }
                            None => false,
                        },
                        None => false,
                    },
                    // The same button on the card of a Liyab library that is open.
                    "sample-put" => match self.studio.chosen_kit {
                        Some(index) => {
                            self.put_lines_in(project::KIT_LIBRARIES[index].sample);
                            true
                        }
                        None => false,
                    },
                    key => self.act(ctx, key),
                };
                if !done {
                    println!("script: no line of a menu is called `{key}`. `menus.rs` has their names.");
                    SCRIPT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                    self.script.clear();
                    self.quitting = true;
                }
                self.waiting_until = self.now() + 0.2;
            }
            Command::Find(text) => {
                self.find_text(&text);
                self.waiting_until = self.now() + 0.2;
            }
            Command::FindHow(how) => {
                self.find.match_case = how.contains("case");
                self.find.whole_word = how.contains("word");
                self.find_refresh();
            }
            Command::ReplaceWith(text) => {
                self.find.with = text;
                self.find.replacing = true;
                self.find.open = true;
            }
            Command::Select(what) => {
                self.select_by_name(&what);
                self.waiting_until = self.now() + 0.2;
            }
            Command::Box(text) => self.asking_type(&text),
            Command::BoxEnter => {
                self.asking_enter = true;
                self.waiting_until = self.now() + 0.2;
            }
            Command::BoxClose => self.asking = None,
            Command::BoxOther => {
                self.asking_other = true;
                self.waiting_until = self.now() + 0.2;
            }
            Command::AskToSave => self.asks_to_save = true,
            Command::TypeHere(text) => {
                self.edits.push(crate::ui_find::Edit::Insert(text));
                self.offer_wanted = Some(false);
                self.waiting_until = self.now() + 0.25;
            }
            Command::Offer => {
                self.offer_wanted = Some(true);
                self.waiting_until = self.now() + 0.25;
            }
            Command::OfferTake(name) => {
                self.take_offered(if name.is_empty() { None } else { Some(name.as_str()) });
                self.waiting_until = self.now() + 0.25;
            }
            Command::Sketch(what, name) => {
                self.sketch_by_name(&what, &name);
                self.waiting_until = self.now() + 0.3;
            }
            Command::Data(what, name) => {
                match what.as_str() {
                    "make" => {
                        if self.data_folder().is_some() || self.save().is_ok() {
                            self.data_make(name.trim(), liyab_core::data::Kind::of(name.trim()));
                        }
                    }
                    "open" => self.data_open(name.trim()),
                    "type" => self.data_type(&name),
                    "put-in" => self.data_put_in(name.trim()),
                    "delete" => self.data_delete(name.trim()),
                    "rename" => {
                        if let Some((old, new)) = name.split_once('>') {
                            self.data_rename(old.trim(), new.trim());
                        }
                    }
                    "ask-rename" => {
                        let old = name.trim().to_string();
                        let typed = liyab_core::data::last_of(&old).to_string();
                        self.ask(crate::ui_find::Asking::DataName { old, typed });
                    }
                    "ask-delete" => self.ask(crate::ui_find::Asking::DataDelete { name: name.trim().to_string() }),
                    _ => self.data_close(),
                }
                self.waiting_until = self.now() + 0.25;
            }
            Command::Break(line) => self.toggle_stop(line),
            Command::BreakAt(line) => {
                if !self.studio.debug.stops.contains(&line) {
                    self.toggle_stop(line);
                }
            }
            Command::RunTo(line) => self.debug_run_to(line),
            Command::Group(name) => {
                self.rail = Some(Rail::Examples);
                if !self.open_groups.remove(&name) {
                    self.open_groups.insert(name);
                }
            }
            Command::NewAs(kind) => self.new_sketch_as(&kind),
            Command::NewSketch => self.new_sketch(),
            Command::OpenFile(path) => self.open_from(&path),
            Command::Save => self.save_and_say(),
            Command::SaveAs(path) => {
                if let Err(error) = self.save_as(&path) {
                    self.warn(error);
                }
            }
            // The one word that shows a window of Windows. It does nothing unless
            // whoever started the run said it may: see `script_may_show_windows`.
            Command::Choose(what) => {
                if Self::script_may_show_windows() {
                    self.file_wanted = Some(if what == "save" {
                        FileWanted::SaveAs
                    } else {
                        FileWanted::Open
                    });
                    // The window is shown before the next frame, and what follows in
                    // the script waits for that frame.
                    self.waiting_until = self.now() + 0.1;
                } else {
                    println!("script: this run may not show a window of Windows. LIYAB_SCRIPT_MAY_SHOW does not say `files`.");
                    SCRIPT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                    self.script.clear();
                    self.quitting = true;
                }
            }
            Command::Hear(line) => self.hear(line),
            Command::CopyOutput => self.copy_output(ctx),
            Command::Serial(what) => match what.as_str() {
                "hold" | "go" => {
                    if self.serial.held.is_some() != (what == "hold") {
                        self.hold_serial();
                    }
                }
                // Said twice they stay on: a step of a lesson may be shown again.
                "times" | "times off" => self.serial.times = what == "times",
                "scale" | "scale off" => self.serial.own_scale = what == "scale",
                "clear" => self.clear_serial(),
                save => {
                    let path = std::path::PathBuf::from(save.trim_start_matches("save").trim());
                    if let Err(error) = self.write_serial(&path) {
                        self.warn(error);
                    }
                }
            },
            Command::Lock(name) => {
                // The list of ports is read afresh: a script may come before the first look.
                self.ports = ports::list();
                self.toggle_port_lock(&name);
            }
            Command::Ports => self.open_port_list = true,
            Command::Port(name) => {
                self.ports = ports::list();
                if self.is_locked(&name) {
                    self.note(Self::locked_words(&name));
                } else if self.ports.iter().any(|port| port.name == name) {
                    self.port = name;
                } else {
                    eprintln!("script: there is no port `{name}` now");
                }
            }
            // The two words that touch a board. They do nothing unless whoever started
            // the run named the port for them: see `script_may_use_the_port`.
            Command::Upload => {
                if self.script_may_use_the_port() {
                    self.verify(true);
                }
            }
            Command::Monitor(on) => {
                if !on {
                    self.monitor = None;
                } else if self.script_may_use_the_port() {
                    self.open_monitor();
                }
            }
            // A line goes to a board only through a monitor that is open, and a script
            // has one open only in a run that was given its port.
            Command::Send(line) => {
                if self.monitor.is_some() {
                    self.to_send = line;
                    self.send_typed();
                } else {
                    println!("script: `send` types a line to the board through the serial monitor, and the monitor is not open.");
                    SCRIPT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                    self.script.clear();
                    self.quitting = true;
                }
            }
            Command::Shot(path) => {
                self.shots.push_back(path);
                self.shot_asked = self.now();
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                    egui::UserData::default(),
                ));
                // The picture is of the next frame. Nothing else happens until it has
                // come, and not sooner than a quarter of a second.
                self.waiting_until = self.now() + 0.25;
            }
            Command::Grow(times) => {
                let once = self.buffer.text.clone();
                self.buffer.text = once.repeat(times.max(1));
                self.cost = (0.0, 0);
                self.cost_whole = (0.0, 0);
            }
            Command::Cost(label) => self.write_cost(&label),
            Command::Leave => self.close_lesson(),
            Command::Expect(place, text) => {
                let found = if place == "peek" {
                    self.peek_says()
                } else {
                    self.says(&place)
                };
                if !found.contains(&text) {
                    // Said on the way out. The rest of the script is not run: what
                    // follows a wrong screen says nothing about a right one.
                    println!("expect {place} {text}\n  is not what it says. It says: {found}");
                    SCRIPT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                    self.script.clear();
                    self.quitting = true;
                }
            }
            Command::Quit => self.quitting = true,
        }
    }

    /// Whether a script may open the port that is chosen, or send a program to it. It may
    /// only when whoever started the run named exactly that port in `LIYAB_SCRIPT_MAY_USE`.
    /// No script of `tools/scripts` is run with it, so none of those can reach a board: a
    /// run on a real board is started by a tool that has first made sure which board is
    /// on the port. Without the name the run ends there, with exit code 3.
    fn script_may_use_the_port(&mut self) -> bool {
        let named = std::env::var("LIYAB_SCRIPT_MAY_USE").unwrap_or_default();
        if crate::script::may_use(&self.port, Some(&named)) {
            return true;
        }
        println!(
            "script: this run may not touch a board. The port that is chosen is `{}`, and LIYAB_SCRIPT_MAY_USE names `{named}`.",
            self.port
        );
        SCRIPT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
        self.script.clear();
        self.quitting = true;
        false
    }

    /// What a part of the window says, so that a script can hold it to its word: the bar
    /// at the bottom, Lia, the Output tab, the editor, the last answer in Ask, the step of
    /// the debugger. It is read from what the window is drawn from, not from the picture.
    fn says(&self, place: &str) -> String {
        match place {
            "scene" => self.studio.scene_status(),
            "light" => self.guide.says(&self.places, self.now()),
            "bar" => self.hint().0,
            "zoom" => format!("{} %", self.settings.zoom_percent()),
            // The port that is chosen, and the ports that are locked.
            "port" => {
                let locked: Vec<&str> = self
                    .ports
                    .iter()
                    .filter(|port| port.locked_by(&self.settings.locked_ports))
                    .map(|port| port.name.as_str())
                    .collect();
                format!(
                    "chosen: {}; locked: {}",
                    if self.port.is_empty() { "none" } else { &self.port },
                    if locked.is_empty() { "none".to_string() } else { locked.join(", ") }
                )
            }
            "window" => if self.full_screen { "full screen" } else { "window" }.to_string(),
            // The menu that is open at the top, and every line of it. The menu of the
            // right button in the editor is read the same way.
            "menu" if self.menus.open.is_none() && self.looking.menu_is_open() => {
                format!("the right button\n{}", self.menus.lines.join("\n"))
            }
            "menu" => self.menus.says(),
            // The bar that finds: what is looked for, and which of how many places.
            "find" => self.find.says(),
            // The words the editor offers at the cursor.
            "offer" => match &self.offering {
                Some(offering) => offering.says(),
                None => "nothing is offered".to_string(),
            },
            // The small window that asks for one thing.
            "box" => self.asking_says(),
            // What is selected in the editor.
            "selection" => {
                let (from, to) = self.workspace.selection;
                match self.buffer.text.get(from..to) {
                    Some(chosen) if !chosen.is_empty() => chosen.to_string(),
                    _ => "nothing is selected".to_string(),
                }
            }
            // What a script cut or copied: it has a clipboard of its own.
            "copied" => self.copied.clone().unwrap_or_else(|| "nothing was copied".to_string()),
            // The lines the simulator stops at.
            "stops" => {
                let mut lines: Vec<usize> = self.studio.debug.stops.iter().copied().collect();
                lines.sort_unstable();
                if lines.is_empty() {
                    "none".to_string()
                } else {
                    format!(
                        "line {}",
                        lines.iter().map(usize::to_string).collect::<Vec<_>>().join(", line ")
                    )
                }
            }
            // The sketches of the sketchbook, by their names, in the order of the list.
            "sketches" => {
                let names: Vec<String> = self
                    .sketches()
                    .iter()
                    .map(|path| crate::ui_find::sketch_name(path))
                    .collect();
                if names.is_empty() { "none".to_string() } else { names.join(", ") }
            }
            // The files beside the sketch, the one in front, and what it holds.
            "data" => self.data_says(),
            // What is underlined in the editor, by its line and its first and last column.
            "marks" => self.marks_say(),
            // The file the sketch was last packed into, and how large it is.
            "archive" => match &self.archived {
                Some(path) => format!(
                    "{}, {} bytes",
                    path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default(),
                    std::fs::metadata(path).map(|about| about.len()).unwrap_or(0)
                ),
                None => "nothing was archived".to_string(),
            },
            // The file in the editor: its name, what it is and where it is kept, whether
            // it was changed since, and the files the File menu lists as recent.
            "file" => {
                let kept = match &self.buffer.origin {
                    Origin::Sketch(path) => format!(
                        "a sketch, kept in {}",
                        path.parent().map(|folder| folder.display().to_string()).unwrap_or_default()
                    ),
                    Origin::Example(_) => "an example, not a sketch yet".to_string(),
                    Origin::Lesson { .. } => "the program of a lesson, not a sketch yet".to_string(),
                };
                let recent: Vec<String> = self
                    .settings
                    .recent
                    .iter()
                    .take(crate::files::SHOWN)
                    .filter_map(|path| std::path::Path::new(path).file_name())
                    .map(|name| name.to_string_lossy().to_string())
                    .collect();
                format!(
                    "{}.rs: {kept}, {}; recent: {}",
                    self.buffer.name,
                    if self.buffer.changed() { "changed since" } else { "as it was saved" },
                    if recent.is_empty() { "none".to_string() } else { recent.join(", ") }
                )
            }
            // What the pointer of the mouse is told, and the word whose menu is open.
            "pointer" => self.pointer_says(),
            // The line and the column the cursor is on in the editor.
            "caret" => match self.workspace.caret {
                Some((line, column)) => format!("line {line}, column {column}"),
                None => "no cursor".to_string(),
            },
            // What the serial monitor has heard, and whether it is listening.
            "serial" => self.serial_says(),
            // The lesson that is open: which, the step it is at, and whether what the
            // step asks of the student has been done.
            "lesson" => match &self.lesson {
                Some(run) => format!(
                    "{}, step {} of {}; {}",
                    run.lesson.id,
                    run.step + 1,
                    run.lesson.steps.len(),
                    match (&run.current().task, self.task_done()) {
                        (None, _) => "nothing is asked",
                        (Some(_), true) => "what it asks is done",
                        (Some(_), false) => "what it asks is not done yet",
                    }
                ),
                None => "no lesson is open".to_string(),
            },
            // The answer in Ask: its title, what she says, and what is shown under that.
            "ask" => self
                .studio
                .reply
                .as_ref()
                .map(|r| {
                    use liyab_core::answers::Manner;
                    let titles: Vec<&str> = r.related.iter().map(|(title, _)| title.as_str()).collect();
                    let offers = matches!(r.manner, Manner::Choose | Manner::Unknown) && !titles.is_empty();
                    format!(
                        "{} {} {} {}{}{}{}{}{}{}{}{}{}",
                        r.title,
                        r.text,
                        r.also,
                        r.more,
                        // The small table, the bands of a resistor and the wires, a line for each.
                        r.rows.iter().map(|row| format!("\n{}: {}", row.name, row.value)).collect::<String>(),
                        if r.bands.is_empty() { String::new() } else { format!("\nbands: {}", r.bands.join(", ")) },
                        r.wires.iter().map(|wire| format!("\nwire: {} to {}", wire.leg, wire.to)).collect::<String>(),
                        // A strip of lights, and how many of them shine in the first of its pictures.
                        r.on_a_strip.as_ref().and_then(|show| show.pictures.first().map(|(_, lights)| (show.pictures.len(), lights))).map_or(String::new(), |(many, lights)| {
                            format!("\na strip: {} of {} lights on, in the first of {many} pictures", lights.iter().filter(|light| **light != [0; 3]).count(), lights.len())
                        }),
                        if r.put { "\n(these lines can be put in)" } else { "" },
                        r.change.as_ref().map_or(String::new(), |value| format!("\n{value}")),
                        if offers { format!("\noffered: {}", titles.join(" | ")) } else { String::new() },
                        if r.guess { format!("\n(my best guess, or did you mean: {})", titles.join(" | ")) } else { String::new() },
                        r.lessons
                            .iter()
                            .map(|one| format!("\nlesson: {}, step {}", one.lesson.title, one.step + 1))
                            .collect::<String>()
                    )
                })
                .unwrap_or_default(),
            "chats" => self.chats_say(),
            // What stands in the box of Ask, where only the student types, and the
            // question the answer is to.
            "ask.box" => format!(
                "box: {}; asked: {}; goes on from: {}",
                if self.studio.question.is_empty() { "empty" } else { &self.studio.question },
                self.studio.asked,
                self.studio.reply.as_ref().and_then(|reply| reply.goes_on_from.as_deref()).unwrap_or("nothing")
            ),
            "debug" => {
                let dbg = &self.studio.debug;
                match dbg.trace.frames.get(dbg.index) {
                    Some(frame) => format!(
                        "Step {}, line {}: {}",
                        dbg.index + 1,
                        frame.line,
                        frame.effect
                    ),
                    None => dbg.trace.end.clone(),
                }
            }
            // The card about the last failure, which stands where her words stood: its
            // title if it has one, what it means, and what to try.
            "card" => match &self.trouble {
                Some(trouble) => {
                    let (title, means) = trouble.words(matches!(self.last, Last::UploadFailed));
                    let tries = trouble
                        .help
                        .as_ref()
                        .map(|help| help.try_this.join("\n"))
                        .unwrap_or_default();
                    let proposed = trouble
                        .diagnostic
                        .as_ref()
                        .and_then(|error| error.fix.as_ref())
                        .map(|fix| crate::ui_lia::proposed_in_words(fix, &self.buffer.text))
                        .unwrap_or_default();
                    format!("{}\n{means}\n{tries}{proposed}", title.unwrap_or_default())
                }
                None => String::new(),
            },
            "lia" => match &self.lesson {
                Some(run) => run.current().say.clone(),
                // Her greeting is shown in the words she speaks it in.
                None if self.said.starts_with("Hello, I am Lia.") => {
                    crate::voice::words("hello").unwrap_or(&self.said).to_string()
                }
                None => self.said.clone(),
            },
            "output" => self
                .output
                .iter()
                .map(|line| line.text.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
            _ => self.buffer.text.clone(),
        }
    }

    /// Writes down how long a frame has taken since the last time this was asked, in a
    /// file in Liyab's home, and starts counting again.
    fn write_cost(&mut self, label: &str) {
        let average = |(total, frames): (f64, u32)| {
            if frames == 0 {
                0.0
            } else {
                1000.0 * total / frames as f64
            }
        };
        let line = format!(
            "{label}: {} lines, drawing {:.2} ms a frame, the whole frame {:.2} ms, over {} frames\n",
            self.buffer.text.lines().count(),
            average(self.cost),
            average(self.cost_whole),
            self.cost.1
        );
        eprint!("{line}");
        let path = self.paths.home.join("measured.txt");
        let before = std::fs::read_to_string(&path).unwrap_or_default();
        let _ = std::fs::create_dir_all(&self.paths.home);
        let _ = std::fs::write(&path, before + &line);
        self.cost = (0.0, 0);
        self.cost_whole = (0.0, 0);
    }

    /// Saves the pictures a script asked for: they arrive a frame or two after the asking.
    fn keep_pictures(&mut self, ctx: &egui::Context) {
        let pictures: Vec<_> = ctx.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
                .collect()
        });
        for picture in pictures {
            let Some(path) = self.shots.pop_front() else {
                continue;
            };
            if let Some(folder) = path.parent() {
                let _ = std::fs::create_dir_all(folder);
            }
            let saved = image::save_buffer(
                &path,
                picture.as_raw(),
                picture.width() as u32,
                picture.height() as u32,
                image::ColorType::Rgba8,
            );
            if let Err(error) = saved {
                eprintln!("could not save {}: {error}", path.display());
            }
        }
        if self.quitting && self.shots.is_empty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        use egui::{Key, KeyboardShortcut, Modifiers};
        let pressed = |key: Key| {
            ctx.input_mut(|input| {
                input.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, key))
            })
        };
        // F11 is the whole screen, as everywhere. With Shift it is the editor alone.
        if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F11)) {
            self.toggle_focus();
        } else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F11)) {
            let on = !self.full_screen;
            self.set_full_screen(ctx, on);
        }
        // The size of the editor's text.
        if pressed(Key::Equals) || pressed(Key::Plus) {
            self.zoom_by(0.1);
        }
        if pressed(Key::Minus) {
            self.zoom_by(-0.1);
        }
        if pressed(Key::Num0) {
            self.zoom_to(1.0);
        }
        if pressed(Key::Num9) {
            self.workspace.fit_zoom = true;
        }
        // Esc puts away what is on top first: a menu, a small window that asks, the bar
        // that finds, the panel that looks inside a word, and then the editor's being
        // alone.
        let on_top =
            self.offering.is_some() || self.menus.open.is_some() || self.asking.is_some() || self.find.open;
        if on_top && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if self.offering.is_some() {
                self.offering = None;
            } else if self.menus.open.is_some() {
                self.menus.close();
            } else if self.asking.is_some() {
                self.asking = None;
            } else {
                self.close_find(ctx);
            }
        }
        if self.looking.peek.is_some()
            && !ctx.memory(|m| m.any_popup_open())
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.close_peek();
        }
        if self.workspace.focus
            && !ctx.memory(|m| m.any_popup_open())
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.workspace.focus = false;
        }
        // Looking inside a word, as the editors students go on to have it: F12 goes to
        // where the word under the cursor is written, Alt+F12 opens it under the line,
        // Alt and the left arrow goes back, and Esc puts the panel away.
        if ctx.input_mut(|i| i.consume_key(Modifiers::ALT, Key::F12)) {
            self.looking.wanted = Some(crate::ui_peek::Wanted::AtTheCursor { go: false });
        } else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F12)) {
            self.looking.wanted = Some(crate::ui_peek::Wanted::AtTheCursor { go: true });
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::ALT, Key::ArrowLeft)) && !self.go_back() {
            self.note("There is nowhere to go back to: F12 on a word goes to where it is written.");
        }
        // The keys of the Edit menu and of the menu of the right button, as the Arduino
        // IDE and the editors students go on to have them. A key with Shift is asked
        // for before the same key without: Shift held as well is still Ctrl and the key.
        let with_shift = |key: Key| {
            ctx.input_mut(|input| {
                input.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, key))
            })
        };
        // The cursor is where the keys work: a menu of the right button that was open
        // has named its own place, and that is over.
        if !ctx.is_context_menu_open() {
            self.menus.target = None;
        }
        let mut wanted: Vec<&'static str> = Vec::new();
        if with_shift(Key::O) {
            wanted.push("symbols");
        }
        if with_shift(Key::I) {
            wanted.push("libraries");
        }
        if with_shift(Key::M) {
            wanted.push("monitor");
        }
        if with_shift(Key::G) {
            wanted.push("find-previous");
        } else if pressed(Key::G) {
            wanted.push("find-next");
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F3)) {
            wanted.push("find-previous");
        } else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F3)) {
            wanted.push("find-next");
        }
        // Ctrl+Shift+C comes from Windows as a copy, like Ctrl+C: with Shift held it is
        // the copy for a forum.
        let forum = ctx.input(|input| {
            input.modifiers.shift && input.events.iter().any(|event| matches!(event, egui::Event::Copy))
        });
        if forum {
            ctx.input_mut(|input| input.events.retain(|event| !matches!(event, egui::Event::Copy)));
            wanted.push("copy-markdown");
        }
        if pressed(Key::T) || ctx.input_mut(|i| i.consume_key(Modifiers::ALT | Modifiers::SHIFT, Key::F)) {
            wanted.push("format");
        }
        for (key, line) in [
            (Key::Slash, "comment"),
            (Key::L, "go-to-line"),
            (Key::F, "find"),
            (Key::H, "replace"),
            (Key::E, "find-selection"),
            (Key::CloseBracket, "indent"),
            (Key::OpenBracket, "outdent"),
        ] {
            if pressed(key) {
                wanted.push(line);
            }
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::F2)) {
            wanted.push("change-all");
        } else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2)) {
            wanted.push("rename");
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F9)) {
            wanted.push("breakpoint");
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::F10)) {
            wanted.push("run-to-line");
        }
        // The list of words at the cursor takes the arrows, Tab and Enter while it is
        // open, before the editor sees them. Ctrl+Space asks for the list.
        self.offering_keys(ctx);
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Space)) {
            self.offer_wanted = Some(true);
        }
        // Tab moves several lines in at once when several are selected, and Shift+Tab
        // moves the lines of the cursor out, as in every editor of programs.
        if ctx.memory(|memory| memory.has_focus(crate::ui_find::editor_id())) {
            let (from, to) = self.workspace.selection;
            let several = self
                .buffer
                .text
                .get(from..to)
                .is_some_and(|chosen| chosen.contains('\n'));
            if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Tab)) {
                wanted.push("outdent");
            } else if several && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
                wanted.push("indent");
            }
        }
        for line in wanted {
            self.act(ctx, line);
        }
        // In the simulator: F8 steps over a function that is called, and Shift+F8 runs
        // to the end of the function the program is in. F10 goes on taking one step,
        // into whatever is called.
        if self.debug_visible() && !self.studio.debug.trace.frames.is_empty() {
            if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F8)) {
                self.debug_out();
            } else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F8)) {
                self.debug_over();
            }
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F10)) {
            if self.debug_visible() {
                self.studio.debug.playing = false;
                self.debug_step(-1);
            }
        } else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F10)) {
            if !self.debug_visible() || self.studio.debug.trace.frames.is_empty() {
                self.start_debug();
            } else {
                self.studio.debug.playing = false;
                self.debug_step(1);
            }
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F5)) {
            if !self.debug_visible() || self.studio.debug.trace.frames.is_empty() {
                self.start_debug();
            }
            let dbg = &mut self.studio.debug;
            if dbg.index + 1 < dbg.trace.frames.len() {
                dbg.playing = !dbg.playing;
            }
        }
        if pressed(Key::J) {
            self.toggle_dock();
        }
        if pressed(Key::R) {
            self.verify(false);
        }
        if pressed(Key::U) {
            self.verify(true);
        }
        // The File menu by its keys. Ctrl+Shift+S is asked for before Ctrl+S, which
        // would take it too: Shift held as well is still Ctrl and S.
        let save_as = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
        if ctx.input_mut(|input| input.consume_shortcut(&save_as)) {
            if !self.buffer.is_nothing() {
                self.file_wanted = Some(FileWanted::SaveAs);
            }
        } else if pressed(Key::S) {
            self.save_and_say();
        }
        // Ctrl+Shift+O, the parts of the sketch, was asked for above.
        if pressed(Key::O) {
            self.file_wanted = Some(FileWanted::Open);
        }
        if pressed(Key::N) {
            self.new_sketch();
        }
    }
}

impl eframe::App for App {
    /// What a script does with the pointer goes in with what the mouse itself sent, a
    /// frame at a time, so that the window answers it as it answers a hand.
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if let Some((events, ctrl)) = self.pointer_frames.pop_front() {
            if ctrl {
                raw_input.modifiers.ctrl = true;
                raw_input.modifiers.command = true;
            }
            raw_input.events.extend(events);
        }
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // File, Open and File, Save as: the window of Windows is shown here, before
        // anything of this frame is drawn, and Liyab waits until it is closed.
        if let Some(wanted) = self.file_wanted.take() {
            self.choose_a_file(wanted);
        }
        self.hear_job();
        self.hear_ready();
        self.hear_monitor();
        self.hear_answer(ctx);
        self.data_keep(ctx);
        crate::aside::still_behind();
        // While a program is copied onto a board that shows up as a drive, Windows is
        // asked not to open a window of its own for that drive.
        if self.takes_a_file() && self.job.as_ref().is_some_and(|job| job.kind == Kind::Upload) {
            crate::autoplay::keep_away();
        }
        // A line that waited for the end of another gets its turn, and an answer in Ask
        // is begun when she has thought about it.
        self.studio.voice.tick();
        let now = self.now();
        self.studio.answer_tick(now);
        // What is plugged in is looked at again every two seconds: it costs nothing to
        // ask, and a board that was just plugged in should simply appear.
        if self.now() - self.ports_asked > 2.0 && !self.building() {
            self.ports_asked = self.now();
            self.ports = ports::list();
            let still_there = self
                .ports
                .iter()
                .any(|port| port.name == self.port && !port.locked_by(&self.settings.locked_ports));
            if !still_there {
                let had_one = !self.port.is_empty();
                self.port = ports::likely_for(&self.ports, &self.settings.locked_ports, self.board.id)
                    .map(|port| port.name.clone())
                    .unwrap_or_default();
                // A board was plugged in, or the one there was pulled out: she sees it.
                let now = self.now();
                if !self.port.is_empty() {
                    self.studio.fidget(Pose::Plug, now, 1.8);
                } else if had_one {
                    self.studio.fidget(Pose::Shrug, now, 1.8);
                }
            }
        }
        // What a step asks for stays done once it was seen to be done.
        let asks = self
            .lesson
            .as_ref()
            .is_some_and(|run| !run.ticked && run.current().check.is_some());
        if asks && self.task_done() {
            if let Some(run) = &mut self.lesson {
                run.ticked = true;
            }
            // The student did what the step asked: a nod, if her hand is out to it.
            self.studio.nod();
        }
        self.studio.free_time = self.lesson.is_none() && self.trouble.is_none()
            && !self.debug_visible() && self.side == Side::Lia && !self.workspace.focus;
        self.studio.want = self.attention();
        self.run_script(ctx);
        // What Liyab remembers is written down soon after it changes, and not only when
        // the window closes: a computer that is shut down with Liyab open closes nothing.
        // A run worked by a script leaves no trace, as when it ends.
        if !self.scripted && self.kept.due(&self.settings, self.now()) {
            let _ = self.settings.save(&self.paths.settings());
        }
        if self.fill_first {
            // The window is made at an ordinary size and then fills the screen, so that
            // stepping down from the whole screen gives a window of a sensible size.
            self.fill_first = false;
            self.full_screen = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        }
        // Somebody asked Windows to close the window: Alt+F4, the taskbar. It closes
        // as it does from its own button, with its closing.
        let asked_to_close = ctx.input(|input| input.viewport().close_requested());
        if asked_to_close && !self.left && !self.quitting && !self.scripted {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.leave(ctx);
        }
        if self.outro_frame(ctx) {
            self.keep_pictures(ctx);
            return;
        }
        if self.intro_frame(ctx) {
            self.keep_pictures(ctx);
            return;
        }
        if self.leaving.is_none() {
            self.keys(ctx);
        }
        // Step once, before either view samples the LED, line or locals.
        if self.debug_visible()
            && self.studio.debug.playing
            && self.now() >= self.studio.debug.advance
        {
            // With a line marked to stop at, Play is on its way somewhere, and goes
            // there quickly. Without one it is there to be watched: two steps a second.
            let pace = if self.studio.debug.stops.is_empty() { 0.48 } else { 0.09 };
            self.studio.debug.advance = self.now() + pace;
            self.debug_step(1);
        }

        self.tidying_tick(ctx);
        if std::mem::take(&mut self.close_menus_soon) {
            Self::close_right_button_menu(ctx);
        }
        self.places.clear();
        let before = Instant::now();
        let before_click = self.studio.serial();
        self.draw(ctx);
        self.asking_window(ctx);
        self.studio.after_click(ctx, before_click, self.now());
        self.popup(ctx);
        self.tuck_frame(ctx);
        self.cost.0 += before.elapsed().as_secs_f64();
        self.cost.1 += 1;
        if let Some(whole) = frame.info().cpu_usage {
            self.cost_whole.0 += whole as f64;
            self.cost_whole.1 += 1;
        }

        self.keep_pictures(ctx);
        // Lia blinks and the build clock ticks without anybody moving the mouse.
        let soon = if self.studio.voice.active() || self.studio.debug.playing {
            55
        } else if self.building() || self.talking() || self.monitor.is_some() || self.getting_ready() {
            80
        } else if !self.settings.reduced_motion && self.side != Side::Board {
            125
        } else {
            400
        };
        ctx.request_repaint_after(std::time::Duration::from_millis(soon));
    }

    fn on_exit(&mut self) {
        self.data_save();
        self.keep_changes();
        self.settings.port = self.port.clone();
        // A run worked by a script leaves no trace in what the user's own runs remember.
        if !self.scripted {
            let _ = self.settings.save(&self.paths.settings());
        }
    }
}

/// The list of questions she had no note for, with one more: the newest two hundred.
/// Nothing when there is nothing to add, because the question is empty or is in the
/// list already, however it was spaced and whichever letters were large.
///
/// The question is kept as it was asked, on one line. It used to be kept with every
/// space taken out, which told two spellings of one question apart from one and left a
/// list nobody could read: `whatisthecorrectwaytodothis`.
fn with_the_question(mut lines: Vec<String>, asked: &str) -> Option<Vec<String>> {
    let question = asked.split_whitespace().collect::<Vec<_>>().join(" ");
    let same = |line: &String| squeezed(line).eq_ignore_ascii_case(&squeezed(&question));
    if question.is_empty() || lines.iter().any(same) {
        return None;
    }
    lines.push(question);
    let from = lines.len().saturating_sub(200);
    Some(lines.split_off(from))
}

/// A text with every space and line end taken out, for seeing whether a student typed
/// what was asked without minding how they spaced it.
pub fn squeezed(text: &str) -> String {
    text.chars()
        .filter(|letter| !letter.is_whitespace())
        .collect()
}

/// A text broken into lines of at most `width` characters, at its spaces. A word longer
/// than that keeps a line to itself.
pub fn wrapped(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// A text a sentence at a time, so that each can have a line of its own.
pub fn sentences(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text.trim();
    // A sentence ends at a full stop that a space and a capital letter follow.
    while let Some(at) = rest
        .char_indices()
        .find(|(at, letter)| {
            *letter == '.'
                && rest[at + 1..].starts_with(' ')
                && rest[at + 2..]
                    .chars()
                    .next()
                    .is_some_and(char::is_uppercase)
        })
        .map(|(at, _)| at)
    {
        found.push(rest[..=at].to_string());
        rest = rest[at + 1..].trim_start();
    }
    if !rest.is_empty() {
        found.push(rest.to_string());
    }
    found
}

/// How long something took, in words. Nothing takes no time at all, so the least is a second.
pub fn seconds(seconds: f32) -> String {
    if seconds < 90.0 {
        format!("{:.0} s", seconds.max(1.0))
    } else {
        format!(
            "{} min {:02} s",
            (seconds / 60.0) as u32,
            (seconds % 60.0) as u32
        )
    }
}

pub fn kilobytes(bytes: u64) -> String {
    format!("{:.0} kB", bytes as f64 / 1024.0)
}

pub fn megabytes(bytes: u64) -> String {
    let megabytes = bytes as f64 / (1024.0 * 1024.0);
    if megabytes >= 1.0 {
        format!("{megabytes:.0} MB")
    } else {
        kilobytes(bytes)
    }
}

/// A part of a file's name: its letters, or a number in it taken as a number.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum NamePart {
    Text(String),
    Number(u64),
}

/// A file's name cut into letters and numbers, to sort names the way they are read:
/// `blink` before `blink-2`, and `blink-10` after `blink-9`.
fn reading_order(path: &std::path::Path) -> Vec<NamePart> {
    let name = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let mut parts = Vec::new();
    let mut letters = String::new();
    let mut digits = String::new();
    for letter in name.chars() {
        if letter.is_ascii_digit() {
            if !letters.is_empty() {
                parts.push(NamePart::Text(std::mem::take(&mut letters)));
            }
            digits.push(letter);
        } else {
            if !digits.is_empty() {
                // A number too long to count sorts as the largest there is.
                parts.push(NamePart::Number(digits.parse().unwrap_or(u64::MAX)));
                digits.clear();
            }
            letters.push(letter);
        }
    }
    if !letters.is_empty() {
        parts.push(NamePart::Text(letters));
    }
    if !digits.is_empty() {
        parts.push(NamePart::Number(digits.parse().unwrap_or(u64::MAX)));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_she_had_no_note_for_is_kept_so_that_it_can_be_read() {
        let kept = with_the_question(Vec::new(), "  how do I  read\ttwo buttons at once? ").unwrap();
        assert_eq!(kept, ["how do I read two buttons at once?"]);
        // The same question again is not kept twice, however it is spaced or written.
        assert!(with_the_question(kept.clone(), "How do I read two buttons at once?").is_none());
        assert!(with_the_question(kept.clone(), "howdoIreadtwobuttonsatonce?").is_none());
        // Nor one that an earlier Liyab kept with its spaces taken out.
        let old = vec!["whatisthecorrectwaytodothis".to_string()];
        assert!(with_the_question(old, "What is the correct way to do this").is_none());
        assert!(with_the_question(kept.clone(), "   ").is_none());
        // The list keeps the newest two hundred.
        let mut many: Vec<String> = (0..200).map(|number| format!("question {number}")).collect();
        many = with_the_question(many, "one more").unwrap();
        assert_eq!(many.len(), 200);
        assert_eq!(many.first().map(String::as_str), Some("question 1"));
        assert_eq!(many.last().map(String::as_str), Some("one more"));
    }

    #[test]
    fn sketches_are_listed_the_way_their_names_are_read() {
        let mut names = [
            "blink-10.rs",
            "wifi-join.rs",
            "blink-2.rs",
            "Blink-9.rs",
            "blink.rs",
            "adc2.rs",
            "adc10.rs",
        ]
        .map(PathBuf::from);
        names.sort_by_cached_key(|path| reading_order(path));
        let read: Vec<String> = names
            .iter()
            .map(|path| path.to_string_lossy().to_string())
            .collect();
        assert_eq!(
            read,
            [
                "adc2.rs",
                "adc10.rs",
                "blink.rs",
                "blink-2.rs",
                "Blink-9.rs",
                "blink-10.rs",
                "wifi-join.rs"
            ]
        );
    }

    #[test]
    fn the_file_of_the_program_carries_the_name_in_full() {
        // The build script cannot read the name from the core, so it is held to it here.
        let build_script = include_str!("../build.rs");
        for field in ["ProductName", "FileDescription"] {
            let said = format!(".set(\"{field}\", \"{}\")", liyab_core::FULL_NAME);
            assert!(build_script.contains(&said), "{field} is not {}", liyab_core::FULL_NAME);
        }
        assert!(env!("CARGO_PKG_DESCRIPTION").starts_with(&liyab_core::announced()));
    }

    #[test]
    fn a_script_names_each_part_of_the_libraries_list() {
        assert_eq!(Shelf::named("liyab"), Some(Shelf::Liyab));
        assert_eq!(Shelf::named("crates"), Some(Shelf::Crates));
        assert_eq!(Shelf::named("in use"), Some(Shelf::InUse));
        assert_eq!(Shelf::named("Servo"), None);
        // A name is one thing only: a crate, a Liyab library or a part of the list.
        for library in project::KIT_LIBRARIES {
            assert!(Shelf::named(library.word).is_none() && Shelf::named(library.name).is_none());
            assert!(project::LIBRARIES.iter().all(|lib| lib.name != library.word && lib.name != library.name));
        }
        assert_eq!(Shelf::default(), Shelf::Liyab);
    }

    #[test]
    fn the_card_about_a_failure_never_blames_the_wrong_thing() {
        // Liyab's own refusal is the words of the card: it used to be answered with "I
        // have no plain words for this one yet. What the compiler says..." while the
        // refusal, in plain words, stood in the Output tab. Seen in the real window on
        // 14 December 2026, with a port that was another board's.
        let refusal = "COM8 is a Raspberry Pi Pico running a program, and that is not the ESP32-C3 Super Mini. Nothing was sent.";
        let own = Trouble {
            diagnostic: None,
            help: explain::of_text(refusal),
            said: Some(refusal.to_string()),
            before: None,
        };
        assert_eq!(own.words(true), (None, refusal));
        // What a tool said, and nobody has put plainly: it is said whose words they are.
        let unknown = Trouble {
            diagnostic: None,
            help: None,
            said: None,
            before: None,
        };
        assert!(unknown.words(true).1.contains("the tool that sends the program"));
        assert!(unknown.words(false).1.contains("the compiler"));
        assert!(!unknown.words(true).1.contains("compiler"));
        // And what has been put plainly comes with its title.
        let known = Trouble {
            diagnostic: None,
            help: explain::of_text("error: Failed to open serial port COM9"),
            said: None,
            before: None,
        };
        assert_eq!(
            known.words(true),
            (Some("Another program is holding the port"), "A serial port can be open in one program at a time.")
        );
        // A chip that is not the one of the board: the title, and under it the chip that
        // is there, by name. Seen on a real ESP32-C3, to which a program for an ESP32-C6
        // was sent on 14 December 2026.
        let tool = "error: espflash::chip_mismatch\n  Chip provided with `-c/--chip` (esp32c6) does not match the detected chip\n  (esp32c3)";
        let chosen = boards::find("esp32-c6-devkitc-1").unwrap();
        let another = Trouble {
            diagnostic: None,
            help: explain::of_text(tool),
            said: upload::the_chip_is_another(tool, chosen),
            before: None,
        };
        let (title, under) = another.words(true);
        assert_eq!(title, Some("The board is not the one chosen at the top"));
        assert!(under.starts_with("The chip on this port is an ESP32-C3."), "{under}");
        assert!(under.contains("the ESP32-C3 Super Mini"), "{under}");
    }

    #[test]
    fn a_long_sentence_is_broken_at_its_spaces() {
        assert_eq!(wrapped("one two three", 7), ["one two", "three"]);
        assert_eq!(
            wrapped("a_word_that_is_too_long to fit", 8),
            ["a_word_that_is_too_long", "to fit"]
        );
        assert_eq!(wrapped("short", 84), ["short"]);
        assert!(wrapped("  ", 84).is_empty());
    }

    #[test]
    fn a_text_is_cut_into_its_sentences() {
        assert_eq!(
            sentences("It needs a nightly Rust. Liyab has no recipe yet."),
            ["It needs a nightly Rust.", "Liyab has no recipe yet."]
        );
        assert_eq!(
            sentences("Its pins work at 3.3 V. 5 V on a pin harms the chip."),
            ["Its pins work at 3.3 V. 5 V on a pin harms the chip."],
            "a figure does not start a sentence"
        );
        assert_eq!(sentences("One sentence"), ["One sentence"]);
        assert!(sentences("").is_empty());
    }

    #[test]
    fn what_a_student_typed_is_found_however_it_is_spaced() {
        assert!(squeezed("delay . delay_millis( 100 );\n").contains(&squeezed("delay_millis(100)")));
        assert!(!squeezed("delay_millis(500)").contains(&squeezed("delay_millis(100)")));
    }

    #[test]
    fn times_and_sizes_are_said_in_words_a_person_uses() {
        assert_eq!(seconds(3.4), "3 s");
        assert_eq!(seconds(751.0), "12 min 31 s");
        assert_eq!(kilobytes(59_392), "58 kB");
        assert_eq!(megabytes(4 * 1024 * 1024), "4 MB");
        assert_eq!(megabytes(8 * 1024), "8 kB");
    }

    #[test]
    fn a_list_is_found_by_its_name() {
        assert_eq!(Rail::named("lessons"), Some(Rail::Lessons));
        assert_eq!(Rail::named("Boards"), Some(Rail::Boards));
        assert_eq!(Rail::named("none"), None);
    }

    #[test]
    fn a_script_waits_for_the_picture_it_asked_for() {
        // No picture is waited for: the script goes on.
        assert_eq!(picture_asked_for(0, 10.0, 99.0), Picture::Go);
        // A frame that took longer than the quarter of a second a script used to wait.
        // The picture has not come, so the next command must not be worked yet.
        assert_eq!(picture_asked_for(1, 10.0, 10.3), Picture::Wait);
        assert_eq!(picture_asked_for(2, 10.0, 14.0), Picture::Wait);
        // One that never comes ends the run as failed. It does not hold it for ever.
        assert_eq!(
            picture_asked_for(1, 10.0, 10.0 + PICTURE_PATIENCE),
            Picture::Lost
        );
    }

    #[test]
    fn a_program_is_built_in_a_project_named_after_where_it_came_from() {
        let lesson = Buffer {
            name: "blink".into(),
            origin: Origin::Lesson {
                lesson: "your-first-light".into(),
                program: "blink".into(),
            },
            text: "a".into(),
            saved: "a".into(),
        };
        assert_eq!(lesson.project_name(), "lesson-your-first-light-blink");
        assert!(!lesson.changed());
        let example = Buffer {
            name: "blink".into(),
            origin: Origin::Example("blink".into()),
            text: "b".into(),
            saved: "a".into(),
        };
        assert_eq!(example.project_name(), "example-blink");
        assert!(example.changed());
    }
}
