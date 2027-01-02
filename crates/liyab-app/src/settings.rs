//! What Liyab remembers from one run to the next: the board, the port, which lessons are
//! done. One small file in Liyab's home, as text anybody can read.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// The smallest and the largest the text of the editor can be made, where one is its
/// ordinary size.
pub const ZOOM_LEAST: f32 = 0.6;
pub const ZOOM_MOST: f32 = 3.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The board that was chosen, by its id.
    pub board: String,
    pub port: String,
    /// The devices that are locked: Liyab never opens their port, never sends a program
    /// to them and never chooses them by itself. Each is kept as `Port::identity` has it.
    pub locked_ports: Vec<String>,
    /// The lessons that were finished, by id.
    pub done: Vec<String>,
    /// The lesson that was open, and the step it was at.
    pub lesson: Option<(String, usize)>,
    /// The sketch that was open: by its file name when it lies in the sketchbook, and
    /// by its whole path when it lies anywhere else.
    pub sketch: Option<String>,
    /// The sketches that were opened or saved last, by their whole paths, newest first:
    /// the list of recent files in the File menu.
    pub recent: Vec<String>,
    pub muted: bool,
    pub reduced_motion: bool,
    /// Window view shared by the workshop and Ask. Old settings use Ember bay.
    pub landscape: u8,
    pub skip_intro: bool,
    /// Whether the window fills the whole screen when a person opens Liyab.
    pub full_screen: bool,
    /// How large the text of the editor is. One is its ordinary size.
    pub zoom: f32,
    /// How wide the student dragged the list on the left and Lia's panel, and how high
    /// the output under the editor. Nothing while they are as Liyab lays them out.
    pub list_width: Option<f32>,
    pub lia_width: Option<f32>,
    pub output_height: Option<f32>,
    /// How many times a person has opened Liyab: Lia greets differently after the first.
    pub starts: u32,
    /// Whether what is asked of Lia is written down on this computer, with her answers.
    pub keep_chats: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            board: String::new(),
            port: String::new(),
            locked_ports: Vec::new(),
            done: Vec::new(),
            lesson: None,
            sketch: None,
            recent: Vec::new(),
            muted: false,
            reduced_motion: false,
            landscape: 0,
            skip_intro: false,
            full_screen: true,
            zoom: 1.0,
            list_width: None,
            lia_width: None,
            output_height: None,
            starts: 0,
            keep_chats: true,
        }
    }
}

impl Settings {
    /// Sets how large the text of the editor is: in steps of a twentieth, within what
    /// can still be read and still shows a line.
    pub fn set_zoom(&mut self, zoom: f32) {
        let zoom = if zoom.is_finite() { zoom } else { 1.0 };
        self.zoom = ((zoom * 20.0).round() / 20.0).clamp(ZOOM_LEAST, ZOOM_MOST);
    }

    /// The size of the editor's text as a whole number of hundredths: 100 is ordinary.
    pub fn zoom_percent(&self) -> u32 {
        (self.zoom * 100.0).round() as u32
    }

    /// What was kept, or the settings of a first run when nothing was or it cannot be read.
    ///
    /// The file is text anybody can change, so what is in it is not taken as it stands. A
    /// size of text outside what `set_zoom` allows becomes the ordinary size: with
    /// `"zoom": 0` the editor showed nothing at all, and with a very large number the
    /// window stood still for most of a minute and then showed nothing (tried on 21
    /// December 2026). A width that is no width is forgotten. The mark some editors put
    /// at the very start of a file they save is no part of it.
    pub fn load(path: &Path) -> Settings {
        let mut settings: Settings = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(text.trim_start_matches('\u{feff}')).ok())
            .unwrap_or_default();
        // A size nobody can have chosen is no size that is a little too large: the text
        // goes back to its ordinary size.
        if !(ZOOM_LEAST..=ZOOM_MOST).contains(&settings.zoom) {
            settings.zoom = 1.0;
        }
        settings.set_zoom(settings.zoom);
        for width in [
            &mut settings.list_width,
            &mut settings.lia_width,
            &mut settings.output_height,
        ] {
            if width.is_some_and(|points| !points.is_finite() || points <= 0.0) {
                *width = None;
            }
        }
        settings
    }

    /// Writes the settings beside their file and then puts them in its place, so that a
    /// computer that loses power in the middle keeps the old file whole. A file that is
    /// half written does not read, and then every lesson a person had done counted as
    /// not done.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)
                .map_err(|error| format!("{}: {error}", folder.display()))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        let beside = path.with_extension("json.new");
        let put_in_place = std::fs::write(&beside, &text).and_then(|()| std::fs::rename(&beside, path));
        if put_in_place.is_ok() {
            return Ok(());
        }
        // Something holds one of the two for a moment: written straight, as it always was.
        let _ = std::fs::remove_file(&beside);
        std::fs::write(path, text).map_err(|error| format!("{}: {error}", path.display()))
    }

    pub fn is_done(&self, lesson: &str) -> bool {
        self.done.iter().any(|done| done == lesson)
    }

    pub fn mark_done(&mut self, lesson: &str) {
        if !self.is_done(lesson) {
            self.done.push(lesson.to_string());
        }
    }
}

/// Sees to it that the settings are written down while Liyab runs, and not only when its
/// window closes.
///
/// They used to be written when the window closed, and at no other time but for a lock
/// on a port. A computer that is shut down with Liyab open closes no window: Windows ends
/// the program. So does a battery that runs out. Every lesson finished since Liyab was
/// opened was then not done, and the board that was chosen was the one before.
pub struct Keeper {
    /// The settings as they were written last.
    written: Settings,
    /// When that was, in the seconds the window counts.
    at: f64,
}

impl Keeper {
    /// The least time between two writings, in seconds: a border that is dragged changes
    /// a width at every frame.
    pub const APART: f64 = 2.0;

    /// Begins with the settings as they stand in the file.
    pub fn new(in_the_file: &Settings) -> Keeper {
        Keeper {
            written: in_the_file.clone(),
            at: f64::NEG_INFINITY,
        }
    }

    /// Whether the settings are to be written now: they are not as they were written
    /// last, and that was `APART` ago or longer. They count as written from then on, so
    /// this says yes once for a change.
    pub fn due(&mut self, settings: &Settings, now: f64) -> bool {
        if now - self.at < Self::APART || *settings == self.written {
            return false;
        }
        self.written = settings.clone();
        self.at = now;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder for a test inside the project's own scratch folder, not in the computer's
    /// temporary files.
    fn scratch(name: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("scratch")
            .join("tests")
            .join(format!("{name}-{}", std::process::id()))
    }

    #[test]
    fn what_changes_is_written_down_soon_and_not_at_every_frame() {
        let mut settings = Settings::default();
        let mut keeper = Keeper::new(&settings);
        assert!(!keeper.due(&settings, 0.0), "nothing had changed, and it was to be written");
        settings.mark_done("your-first-light");
        assert!(keeper.due(&settings, 10.0), "a lesson was finished, and that was not written down");
        assert!(!keeper.due(&settings, 10.1), "one change was written twice");
        // A border that is dragged changes a width at every frame. It is written once the
        // time has passed, as it stands then, and not once a frame.
        settings.list_width = Some(240.0);
        assert!(!keeper.due(&settings, 10.2));
        settings.list_width = Some(250.0);
        assert!(!keeper.due(&settings, 11.9));
        assert!(keeper.due(&settings, 12.0));
        assert!(!keeper.due(&settings, 60.0), "nothing changed again, and it was to be written");
    }

    #[test]
    fn what_is_saved_is_what_is_loaded() {
        let folder = scratch("settings");
        let path = folder.join("settings.json");
        let mut settings = Settings {
            board: "esp32-c3-supermini".into(),
            port: "COM6".into(),
            landscape: 4,
            ..Default::default()
        };
        settings.mark_done("your-first-light");
        settings.mark_done("your-first-light");
        settings.lesson = Some(("functions".into(), 3));
        settings.recent = vec!["D:\\class\\light.rs".into()];
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path), settings);
        assert_eq!(settings.done.len(), 1, "a lesson is done once");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_file_that_is_missing_or_broken_gives_a_first_run() {
        let folder = scratch("settings-broken");
        assert_eq!(
            Settings::load(&folder.join("none.json")),
            Settings::default()
        );
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("settings.json");
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
        // A file from an older Liyab, with less in it, still loads, and what it does
        // not say is as on a first run: the whole screen, text at its ordinary size.
        std::fs::write(&path, r#"{"board":"esp32-c6-devkitc-1"}"#).unwrap();
        let older = Settings::load(&path);
        assert_eq!(older.board, "esp32-c6-devkitc-1");
        assert!(older.full_screen && older.zoom == 1.0 && older.list_width.is_none());
        assert!(older.recent.is_empty());
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn what_a_hand_wrote_into_the_file_is_brought_within_bounds() {
        let folder = scratch("settings-by-hand");
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("settings.json");
        for (written, zoom) in [
            (r#"{"zoom": 1e30}"#, 1.0),
            (r#"{"zoom": 0}"#, 1.0),
            (r#"{"zoom": -3}"#, 1.0),
            (r#"{"zoom": 3.05}"#, 1.0),
            (r#"{"zoom": 1.13}"#, 1.15),
            (r#"{"zoom": 1.5}"#, 1.5),
            (r#"{"zoom": 0.6}"#, ZOOM_LEAST),
            (r#"{"zoom": 3.0}"#, ZOOM_MOST),
        ] {
            std::fs::write(&path, written).unwrap();
            assert_eq!(Settings::load(&path).zoom, zoom, "{written}");
        }
        std::fs::write(&path, r#"{"list_width": -500, "lia_width": 0, "output_height": 240.0}"#).unwrap();
        let widths = Settings::load(&path);
        assert_eq!((widths.list_width, widths.lia_width, widths.output_height), (None, None, Some(240.0)));
        // Saved by an editor that puts its mark before the first letter.
        std::fs::write(&path, "\u{feff}{\"board\":\"pico\",\"done\":[\"your-first-light\"]}").unwrap();
        let marked = Settings::load(&path);
        assert_eq!(marked.board, "pico");
        assert!(marked.is_done("your-first-light"));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn saving_leaves_one_whole_file_and_nothing_beside_it() {
        let folder = scratch("settings-whole");
        let path = folder.join("settings.json");
        let mut settings = Settings::default();
        for round in 0..3 {
            settings.mark_done(&format!("lesson-{round}"));
            settings.save(&path).unwrap();
            assert_eq!(Settings::load(&path), settings);
        }
        let kept: Vec<String> = std::fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(kept, ["settings.json"]);
        // What a save that was cut short left beside it does not stand in the way.
        std::fs::write(path.with_extension("json.new"), "{ half").unwrap();
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path), settings);
        assert!(!path.with_extension("json.new").exists());
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_text_of_the_editor_grows_in_steps_and_stays_within_bounds() {
        let mut settings = Settings::default();
        assert_eq!(settings.zoom_percent(), 100);
        settings.set_zoom(1.13);
        assert_eq!(settings.zoom_percent(), 115);
        settings.set_zoom(0.1);
        assert_eq!(settings.zoom, ZOOM_LEAST);
        settings.set_zoom(40.0);
        assert_eq!(settings.zoom, ZOOM_MOST);
        settings.set_zoom(f32::NAN);
        assert_eq!(settings.zoom_percent(), 100);
    }
}
