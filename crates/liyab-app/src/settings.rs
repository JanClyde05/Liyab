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
    pub fn load(path: &Path) -> Settings {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)
                .map_err(|error| format!("{}: {error}", folder.display()))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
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
