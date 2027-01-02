//! The window of Windows that chooses a file, and the folder of a file in File Explorer.
//!
//! Liyab keeps a person's sketches in one folder, the sketchbook, and lists them at the
//! left. A sketch can also lie anywhere else: on a memory stick, in the folder of a class,
//! among the downloads. For opening one from there, and for saving one where a person
//! chooses, Liyab asks Windows for its own window, the one every program shows. It knows
//! the drives, the network and the places that person uses.
//!
//! While that window is open the window of Liyab waits, as every program's does.
//!
//! A run worked by a script never opens one by itself: it would stand in front of whoever
//! uses the computer, and nothing could answer it. A script names the file itself, with
//! `open-file` and `save-as`. `liyab --choose` shows the window alone, to see that Windows
//! is asked rightly, and `tools\files-window.ps1` answers it without a hand.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicIsize, Ordering};

/// The window of Liyab, as Windows knows it: it waits while a file is chosen, and the
/// window that chooses stands on it. 0 is none.
static OWNER: AtomicIsize = AtomicIsize::new(0);

/// What the window that opens a sketch is called, and the one that saves one.
pub const TITLE_OPEN: &str = "Open a sketch";
pub const TITLE_SAVE: &str = "Save the sketch as";
pub const TITLE_WRITE: &str = "Write what the board said into a file";
pub const TITLE_CHATS: &str = "Save a copy of my chats with Lia";
/// The kinds of file each of them shows: a name and a pattern, each ended by a nought, and the list by
/// one more. The first is the one that is chosen, and its end is put on a name that has none.
const SKETCHES: (&str, &str) = ("Rust sketches (*.rs)\0*.rs\0All files (*.*)\0*.*\0\0", "rs");
const WRITTEN: (&str, &str) =
    ("Text, as it came (*.txt)\0*.txt\0The numbers, as a table (*.csv)\0*.csv\0All files (*.*)\0*.*\0\0", "txt");

const CHATS: (&str, &str) =
    ("Text to read (*.txt)\0*.txt\0Lines for a program to learn from (*.jsonl)\0*.jsonl\0All files (*.*)\0*.*\0\0", "txt");

/// The largest file Liyab opens as a sketch. A program for a microcontroller is a few
/// thousand letters, and a file of many millions is something else that ends in `.rs`.
pub const LARGEST: u64 = 1_000_000;

/// How many files the list of recent ones keeps, and how many of them the menu shows.
pub const REMEMBERED: usize = 8;
pub const SHOWN: usize = 5;

/// Says which window is Liyab's, once, when it is made.
pub fn belongs_to(window: isize) {
    OWNER.store(window, Ordering::Relaxed);
}

/// Has a person choose a file to open, beginning in `folder`. Nothing when they close
/// the window without choosing.
pub fn choose_to_open(folder: &Path) -> Option<PathBuf> {
    os::choose(OWNER.load(Ordering::Relaxed), TITLE_OPEN, folder, "", false, SKETCHES)
}

/// Has a person say where a sketch is saved and under which name, beginning in `folder`
/// with `name` offered. Windows asks before a file that is there is written over.
pub fn choose_to_save(folder: &Path, name: &str) -> Option<PathBuf> {
    os::choose(OWNER.load(Ordering::Relaxed), TITLE_SAVE, folder, name, true, SKETCHES)
}

/// Has a person say where the lines of the serial monitor are written, and as text or as a table.
pub fn choose_to_write(folder: &Path, name: &str) -> Option<PathBuf> {
    os::choose(OWNER.load(Ordering::Relaxed), TITLE_WRITE, folder, name, true, WRITTEN)
}

/// Has a person say where a copy of the chats with Lia is written, and as what.
pub fn choose_to_keep_chats(folder: &Path, name: &str) -> Option<PathBuf> {
    os::choose(OWNER.load(Ordering::Relaxed), TITLE_CHATS, folder, name, true, CHATS)
}

/// Opens the folder of a file in File Explorer, with the file marked.
pub fn show_in_its_folder(file: &Path) -> Result<(), String> {
    os::show(file, true)
}

/// Opens a folder in File Explorer.
pub fn open_folder(folder: &Path) -> Result<(), String> {
    os::show(folder, false)
}

/// Puts a file, or a folder with what is in it, in the Recycle Bin of Windows, from where it
/// can be taken back. Nothing is asked by Windows: Liyab has asked already, in its own words.
pub fn recycle(file: &Path) -> Result<(), String> {
    let whole = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
    if !whole.exists() {
        return Err(format!("{} is not there any more.", whole.display()));
    }
    os::recycle(OWNER.load(Ordering::Relaxed), &whole)
}

/// Whether a file can be a sketch, by its name: Liyab builds Rust, and a file of Rust ends
/// in `.rs`, in small letters or large.
pub fn is_rust(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("rs"))
}

/// The path a sketch is saved under when a person named it: with `.rs` at its end, whatever
/// they typed. `notes` becomes `notes.rs` and `light.v2` becomes `light.v2.rs`: nothing
/// of the name is taken away, and a sketch that does not end in `.rs` could not be
/// opened again.
pub fn as_rust(path: &Path) -> PathBuf {
    if is_rust(path) {
        return path.to_path_buf();
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".rs");
    path.with_file_name(name)
}

/// Puts a file at the head of the list of recent ones. A file is in the list once,
/// however its name was written, and the list keeps the newest `REMEMBERED`.
pub fn remember(recent: &mut Vec<String>, path: &Path) {
    let path = path.to_string_lossy().to_string();
    recent.retain(|kept| !same_file(kept, &path));
    recent.insert(0, path);
    recent.truncate(REMEMBERED);
}

/// Takes a file out of the list of recent ones: it is not there any more.
pub fn forget(recent: &mut Vec<String>, path: &Path) {
    let path = path.to_string_lossy().to_string();
    recent.retain(|kept| !same_file(kept, &path));
}

/// Whether two paths name the same file as Windows sees it: large and small letters are
/// one there, and so are the two kinds of stroke between folders.
fn same_file(one: &str, other: &str) -> bool {
    let plain = |path: &str| path.replace('/', "\\").to_lowercase();
    plain(one) == plain(other)
}

/// The folder a file lies in, said shortly: its last name, as `class` for
/// `D:\school\class\light.rs`. The whole path is in the hint of the row.
pub fn short_folder(path: &Path) -> String {
    path.parent()
        .and_then(|folder| folder.file_name().or_else(|| Some(folder.as_os_str())))
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default()
}

#[cfg(all(windows, target_pointer_width = "64"))]
mod os {
    use std::ffi::{OsStr, OsString};
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};

    /// What Windows is handed to show its window for a file: `OPENFILENAMEW`, field for
    /// field in the order and the sizes its documentation gives. Windows reads them all.
    /// Rust cannot see it do so, and would call most of them unused.
    #[repr(C)]
    #[allow(dead_code)]
    pub struct Asked {
        size: u32,
        owner: isize,
        instance: isize,
        filter: *const u16,
        custom_filter: *mut u16,
        custom_filter_length: u32,
        filter_index: u32,
        file: *mut u16,
        file_length: u32,
        file_title: *mut u16,
        file_title_length: u32,
        folder: *const u16,
        title: *const u16,
        flags: u32,
        file_offset: u16,
        file_extension: u16,
        default_extension: *const u16,
        custom_data: isize,
        hook: isize,
        template_name: *const u16,
        reserved_pointer: *mut core::ffi::c_void,
        reserved: u32,
        flags_more: u32,
    }

    /// Ask before a file that is there is written over.
    const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
    /// No box for "open as read only".
    const OFN_HIDEREADONLY: u32 = 0x0000_0004;
    /// Leave the folder the program works in where it is.
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
    /// The window with the places at the left, not the one of Windows 3.
    const OFN_EXPLORER: u32 = 0x0008_0000;

    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(asked: *mut Asked) -> i32;
        fn GetSaveFileNameW(asked: *mut Asked) -> i32;
    }

    /// A text as Windows reads it: sixteen bits a letter, and a nought at its end.
    fn wide(text: &OsStr) -> Vec<u16> {
        text.encode_wide().chain(Some(0)).collect()
    }

    pub fn choose(
        owner: isize,
        title: &str,
        folder: &Path,
        name: &str,
        saving: bool,
        (kinds, end): (&str, &str),
    ) -> Option<PathBuf> {
        let filter: Vec<u16> = kinds.encode_utf16().collect();
        let title = wide(OsStr::new(title));
        let folder = wide(folder.as_os_str());
        let extension = wide(OsStr::new(end));
        // Where Windows writes the path that was chosen. It begins with the name that is
        // offered, and is far longer than a path can be.
        let mut file = vec![0u16; 4096];
        for (at, unit) in OsStr::new(name).encode_wide().take(file.len() - 1).enumerate() {
            file[at] = unit;
        }
        let mut asked = Asked {
            size: std::mem::size_of::<Asked>() as u32,
            owner,
            instance: 0,
            filter: filter.as_ptr(),
            custom_filter: std::ptr::null_mut(),
            custom_filter_length: 0,
            filter_index: 1,
            file: file.as_mut_ptr(),
            file_length: file.len() as u32,
            file_title: std::ptr::null_mut(),
            file_title_length: 0,
            folder: folder.as_ptr(),
            title: title.as_ptr(),
            flags: OFN_EXPLORER
                | OFN_HIDEREADONLY
                | OFN_NOCHANGEDIR
                | OFN_PATHMUSTEXIST
                | if saving { OFN_OVERWRITEPROMPT } else { OFN_FILEMUSTEXIST },
            file_offset: 0,
            file_extension: 0,
            default_extension: extension.as_ptr(),
            custom_data: 0,
            hook: 0,
            template_name: std::ptr::null(),
            reserved_pointer: std::ptr::null_mut(),
            reserved: 0,
            flags_more: 0,
        };
        // Windows shows its window and comes back when it is closed. Every text it was
        // handed lives until then, and it writes only into `file`, within its length.
        let chosen = unsafe {
            if saving {
                GetSaveFileNameW(&mut asked)
            } else {
                GetOpenFileNameW(&mut asked)
            }
        };
        if chosen == 0 {
            return None;
        }
        let length = file.iter().position(|unit| *unit == 0).unwrap_or(file.len());
        Some(PathBuf::from(OsString::from_wide(&file[..length])))
    }

    pub fn show(path: &Path, marked: bool) -> Result<(), String> {
        let mut explorer = std::process::Command::new("explorer.exe");
        if marked {
            // File Explorer reads this one word its own way: the path in quotes after the
            // comma, and no quotes round the whole.
            explorer.raw_arg(format!("/select,\"{}\"", path.display()));
        } else {
            explorer.arg(path);
        }
        explorer
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("File Explorer could not be opened: {error}"))
    }

    /// What Windows is handed to move, copy or delete files as File Explorer does:
    /// `SHFILEOPSTRUCTW`, field for field. On a PC of 64 bits it is 56 bytes.
    #[repr(C)]
    #[allow(dead_code)]
    pub struct Moved {
        owner: isize,
        what: u32,
        from: *const u16,
        to: *const u16,
        flags: u16,
        any_stopped: i32,
        names: *mut core::ffi::c_void,
        title: *const u16,
    }

    /// Delete.
    const FO_DELETE: u32 = 3;
    /// Show no window while it works.
    const FOF_SILENT: u16 = 0x0004;
    /// Do not ask "are you sure".
    const FOF_NOCONFIRMATION: u16 = 0x0010;
    /// Into the Recycle Bin, not away for good.
    const FOF_ALLOWUNDO: u16 = 0x0040;
    /// Show no window when it goes wrong: the number it gives back says so.
    const FOF_NOERRORUI: u16 = 0x0400;

    #[link(name = "shell32")]
    extern "system" {
        fn SHFileOperationW(moved: *mut Moved) -> i32;
    }

    pub fn recycle(owner: isize, file: &Path) -> Result<(), String> {
        // The list of files to delete: each ended by a nought, and the list by one more.
        let mut from: Vec<u16> = file.as_os_str().encode_wide().collect();
        from.extend([0, 0]);
        let mut moved = Moved {
            owner,
            what: FO_DELETE,
            from: from.as_ptr(),
            to: std::ptr::null(),
            flags: FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI,
            any_stopped: 0,
            names: std::ptr::null_mut(),
            title: std::ptr::null(),
        };
        // Windows reads the list, which lives until it is back, and writes only into
        // what it was handed.
        let said = unsafe { SHFileOperationW(&mut moved) };
        if said != 0 || moved.any_stopped != 0 || file.exists() {
            return Err(format!(
                "{} could not be put in the Recycle Bin (Windows said {said}). It is still where it was.",
                file.display()
            ));
        }
        Ok(())
    }

    #[cfg(test)]
    pub fn size_of_what_windows_is_handed() -> usize {
        std::mem::size_of::<Asked>()
    }

    #[cfg(test)]
    pub fn size_of_what_is_handed_to_delete() -> usize {
        std::mem::size_of::<Moved>()
    }
}

#[cfg(not(all(windows, target_pointer_width = "64")))]
mod os {
    use std::path::{Path, PathBuf};

    pub fn choose(
        _owner: isize,
        _title: &str,
        _folder: &Path,
        _name: &str,
        _saving: bool,
        _kinds: (&str, &str),
    ) -> Option<PathBuf> {
        None
    }

    pub fn show(_path: &Path, _marked: bool) -> Result<(), String> {
        Err("Liyab opens folders on Windows only, so far.".to_string())
    }

    pub fn recycle(_owner: isize, _file: &Path) -> Result<(), String> {
        Err("Liyab knows the Recycle Bin of Windows only, so far.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sketch_is_a_file_of_rust_whatever_its_letters() {
        assert!(is_rust(Path::new("D:\\class\\light.rs")));
        assert!(is_rust(Path::new("LIGHT.RS")));
        assert!(!is_rust(Path::new("light.ino")));
        assert!(!is_rust(Path::new("light")));
        assert!(!is_rust(Path::new("rs")));
        // What a person names is saved as Rust: a sketch that does not end in `.rs`
        // could not be opened again.
        assert_eq!(as_rust(Path::new("D:\\class\\light")), PathBuf::from("D:\\class\\light.rs"));
        assert_eq!(as_rust(Path::new("light.v2")), PathBuf::from("light.v2.rs"));
        assert_eq!(as_rust(Path::new("light.RS")), PathBuf::from("light.RS"));
    }

    #[test]
    fn the_newest_file_is_first_and_none_is_there_twice() {
        let mut recent = Vec::new();
        remember(&mut recent, Path::new("D:\\class\\light.rs"));
        remember(&mut recent, Path::new("D:\\class\\servo.rs"));
        assert_eq!(recent, ["D:\\class\\servo.rs", "D:\\class\\light.rs"]);
        // The same file, written another way, moves to the front and is not there twice.
        remember(&mut recent, Path::new("d:/CLASS/Light.rs"));
        assert_eq!(recent, ["d:/CLASS/Light.rs", "D:\\class\\servo.rs"]);
        for number in 0..20 {
            remember(&mut recent, Path::new(&format!("D:\\many\\sketch-{number}.rs")));
        }
        assert_eq!(recent.len(), REMEMBERED);
        assert_eq!(recent[0], "D:\\many\\sketch-19.rs");
        assert!(SHOWN <= REMEMBERED);
        // A file that is gone leaves the list, however its name was written.
        forget(&mut recent, Path::new("d:/many/SKETCH-19.rs"));
        assert_eq!(recent.len(), REMEMBERED - 1);
        assert_eq!(recent[0], "D:\\many\\sketch-18.rs");
    }

    #[test]
    fn a_folder_is_said_by_its_last_name() {
        assert_eq!(short_folder(Path::new("D:\\school\\class\\light.rs")), "class");
        assert_eq!(short_folder(Path::new("D:\\light.rs")), "D:\\");
        assert_eq!(short_folder(Path::new("light.rs")), "");
    }

    #[cfg(all(windows, target_pointer_width = "64"))]
    #[test]
    fn windows_is_handed_what_it_expects() {
        // `OPENFILENAMEW` is 152 bytes on a PC of 64 bits. Windows reads the size first
        // and shows nothing when it is another.
        assert_eq!(os::size_of_what_windows_is_handed(), 152);
        // `SHFILEOPSTRUCTW` is 56 bytes there: Windows finds each field by its place.
        assert_eq!(os::size_of_what_is_handed_to_delete(), 56);
        // A file that is not there is not looked for in the bin.
        assert!(recycle(Path::new("scratch\\no-such-file-anywhere.rs")).unwrap_err().contains("not there any more"));
    }
}
