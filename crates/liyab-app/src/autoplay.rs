//! Keeps Windows from opening a window of its own for the drive a board becomes.
//!
//! A board of the Pico family takes a program as a file. It restarts as a small drive, the
//! file is copied onto it, and the drive is gone again a second later. Windows treats that
//! drive as it treats a memory stick that is plugged in: with AutoPlay it asks what to do
//! with it, or opens a window of File Explorer for it, at every upload. On 14 December 2026
//! a morning of uploads to a real RP2040-Zero left three such windows on the screen, each
//! of them in front of what was being worked on.
//!
//! Before Windows does that, it asks the window that is in front, with a message named
//! `QueryCancelAutoPlay`, and it leaves the drive alone when the answer is yes. Liyab says
//! yes while it is copying a program onto such a board and for a few seconds after, and at
//! no other time: a memory stick that is plugged in while Liyab does something else is
//! Windows' business. The setting of the computer is not touched.
//!
//! Only the window in front is asked. A run by a script is off the screen and never in
//! front, so this does nothing for it: `tools/hardware/window.ps1` closes the window of
//! File Explorer that such a run leaves.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::Instant;

/// How long after the last word of `keep_away` the answer is still yes. Windows asks a
/// moment after the drive shows up, and by then the copying may be over.
const LINGERS_MS: u64 = 5_000;

/// The moment up to which the answer is yes, in milliseconds since `clock` began. 0 is
/// never.
static UNTIL: AtomicU64 = AtomicU64::new(0);

fn clock() -> u64 {
    static BEGAN: OnceLock<Instant> = OnceLock::new();
    // One more than the time that has passed, so that 0 can stand for never.
    BEGAN.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}

/// Says that a program is being copied onto a board that shows up as a drive. It is said
/// on every frame while that goes on.
pub fn keep_away() {
    UNTIL.store(clock() + LINGERS_MS, Ordering::Relaxed);
}

/// Whether Windows is to leave a drive that shows up now alone.
pub fn keeping_away() -> bool {
    clock() < UNTIL.load(Ordering::Relaxed)
}

/// Has the window answer the question of Windows from now on. `window` is the handle the
/// window has on Windows; on another system this does nothing.
pub fn answer_for(window: isize) {
    os::answer_for(window);
}

#[cfg(all(windows, target_pointer_width = "64"))]
mod os {
    use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};

    /// The number Windows gave the message `QueryCancelAutoPlay` on this computer.
    static QUESTION: AtomicU32 = AtomicU32::new(0);
    /// What answered the messages of the window before this did. Every message that is
    /// not the question goes on to it, unchanged.
    static BEFORE: AtomicIsize = AtomicIsize::new(0);
    const GWLP_WNDPROC: i32 = -4;
    /// How Windows calls what answers the messages of a window.
    type Answers = unsafe extern "system" fn(isize, u32, usize, isize) -> isize;

    #[link(name = "user32")]
    extern "system" {
        fn RegisterWindowMessageW(name: *const u16) -> u32;
        fn SetWindowLongPtrW(window: isize, index: i32, value: isize) -> isize;
        fn CallWindowProcW(before: isize, window: isize, message: u32, first: usize, second: isize) -> isize;
        fn DefWindowProcW(window: isize, message: u32, first: usize, second: isize) -> isize;
    }

    unsafe extern "system" fn answer(window: isize, message: u32, first: usize, second: isize) -> isize {
        let question = QUESTION.load(Ordering::Relaxed);
        if question != 0 && message == question && super::keeping_away() {
            // Yes: leave the drive alone.
            return 1;
        }
        match BEFORE.load(Ordering::Relaxed) {
            0 => DefWindowProcW(window, message, first, second),
            before => CallWindowProcW(before, window, message, first, second),
        }
    }

    pub fn answer_for(window: isize) {
        if window == 0 || BEFORE.load(Ordering::Relaxed) != 0 {
            return;
        }
        let name: Vec<u16> = "QueryCancelAutoPlay".encode_utf16().chain(Some(0)).collect();
        // The window belongs to this thread, and its messages are handed out by this
        // thread, so none arrives between the two lines that follow the question.
        unsafe {
            let question = RegisterWindowMessageW(name.as_ptr());
            if question == 0 {
                return;
            }
            QUESTION.store(question, Ordering::Relaxed);
            let ours: Answers = answer;
            let before = SetWindowLongPtrW(window, GWLP_WNDPROC, ours as usize as isize);
            BEFORE.store(before, Ordering::Relaxed);
        }
    }
}

#[cfg(not(all(windows, target_pointer_width = "64")))]
mod os {
    pub fn answer_for(_window: isize) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_is_yes_only_around_a_copy_to_a_board() {
        // One test, because the moment is kept in one place for the whole program.
        UNTIL.store(0, Ordering::Relaxed);
        assert!(!keeping_away(), "yes before anything was copied");
        keep_away();
        assert!(keeping_away());
        // It lingers, and then it is over: the moment is in the future by its length.
        let until = UNTIL.load(Ordering::Relaxed);
        assert!(until > clock() && until <= clock() + LINGERS_MS);
        UNTIL.store(clock().saturating_sub(1), Ordering::Relaxed);
        assert!(!keeping_away(), "yes after the time was up");
        UNTIL.store(0, Ordering::Relaxed);
    }
}
