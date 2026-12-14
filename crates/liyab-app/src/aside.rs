//! Keeps the window of a run by a script from being the window in front.
//!
//! A script works the window off the edge of the screen while somebody else uses the
//! computer. The window is made without being put in front. But Windows also puts a window
//! in front by itself: when the window in front is closed, the next one below it gets the
//! keyboard, and that can be the one off the screen. It was seen on 13 December 2026 and
//! again on the 14th, at 11:29: the window of a script had the keyboard, and whatever the
//! owner typed then would have gone to a window he could not see.
//!
//! A window that carries the mark `WS_EX_NOACTIVATE` is never chosen that way, and a click
//! does not bring it in front either. The window toolkit writes the marks of a window anew
//! when the window changes its kind (the whole screen, a window, put away), so the mark is
//! looked at on every frame and put back. And if the window is in front after all, because
//! it got there in the moment before it had its mark, it hands the front to the window
//! below it.
//!
//! This is only for a run with `--aside`. A window a person opened is theirs to bring in
//! front.

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

/// Whether this run was started with `--aside`.
static ASKED: AtomicBool = AtomicBool::new(false);
/// The window that stays behind, as Windows knows it. 0 is none.
static WINDOW: AtomicIsize = AtomicIsize::new(0);

/// Said once, when the options of the run are read.
pub fn asked_for(aside: bool) {
    ASKED.store(aside, Ordering::Relaxed);
}

/// Has this window stay behind from now on, if the run was started aside.
pub fn keep_behind(window: isize) {
    if ASKED.load(Ordering::Relaxed) {
        WINDOW.store(window, Ordering::Relaxed);
        still_behind();
    }
}

/// Looks at the mark again, and at which window is in front. Called on every frame. It
/// does nothing in a run that was not started aside.
pub fn still_behind() {
    let window = WINDOW.load(Ordering::Relaxed);
    if window != 0 {
        os::stay_behind(window);
    }
}

#[cfg(all(windows, target_pointer_width = "64"))]
mod os {
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_NOACTIVATE: isize = 0x0800_0000;
    const WS_EX_TOOLWINDOW: isize = 0x0000_0080;
    const GW_HWNDNEXT: u32 = 2;

    #[link(name = "user32")]
    extern "system" {
        fn GetWindowLongPtrW(window: isize, index: i32) -> isize;
        fn SetWindowLongPtrW(window: isize, index: i32, value: isize) -> isize;
        fn GetForegroundWindow() -> isize;
        fn SetForegroundWindow(window: isize) -> i32;
        fn GetWindow(window: isize, which: u32) -> isize;
        fn GetShellWindow() -> isize;
        fn IsWindowVisible(window: isize) -> i32;
        fn IsIconic(window: isize) -> i32;
        fn GetWindowTextLengthW(window: isize) -> i32;
        fn GetWindowThreadProcessId(window: isize, process: *mut u32) -> u32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcessId() -> u32;
    }

    pub fn stay_behind(window: isize) {
        // Every call here asks Windows about a window by its handle and changes nothing of
        // any other program's. A handle that is no longer a window is answered with 0.
        unsafe {
            let marks = GetWindowLongPtrW(window, GWL_EXSTYLE);
            if marks & WS_EX_NOACTIVATE == 0 {
                SetWindowLongPtrW(window, GWL_EXSTYLE, marks | WS_EX_NOACTIVATE);
            }
            if GetForegroundWindow() == window {
                hand_the_front_on(window);
            }
        }
    }

    /// Gives the front to the next window below this one that a person could be working
    /// in: one that shows, is not put away, has a name, and is another program's. When
    /// there is none, to the desktop.
    unsafe fn hand_the_front_on(window: isize) {
        let mut next = GetWindow(window, GW_HWNDNEXT);
        let mut looked = 0;
        while next != 0 && looked < 400 {
            let mut process = 0u32;
            GetWindowThreadProcessId(next, &mut process);
            let a_persons = IsWindowVisible(next) != 0
                && IsIconic(next) == 0
                && GetWindowTextLengthW(next) > 0
                && GetWindowLongPtrW(next, GWL_EXSTYLE) & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) == 0
                && process != GetCurrentProcessId();
            if a_persons {
                SetForegroundWindow(next);
                return;
            }
            next = GetWindow(next, GW_HWNDNEXT);
            looked += 1;
        }
        let desktop = GetShellWindow();
        if desktop != 0 {
            SetForegroundWindow(desktop);
        }
    }
}

#[cfg(not(all(windows, target_pointer_width = "64")))]
mod os {
    pub fn stay_behind(_window: isize) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_a_person_opened_is_left_as_it_is() {
        // Without `--aside` no window is remembered, so nothing is ever asked of Windows.
        asked_for(false);
        keep_behind(12345);
        assert_eq!(WINDOW.load(Ordering::Relaxed), 0);
        still_behind();
    }
}
