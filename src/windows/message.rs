//! Saying that a link could not be opened.

use super::wide;
use doorman::launch::NotOpened;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MB_ICONWARNING, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW,
};

/// Show why a row went nowhere, until that is dismissed.
// shortcut: a box of its own, until the picker says it in the row, as on
// Linux.
pub fn show_failure(failure: &NotOpened) {
    let (text, title) = (wide(&format!("Doorman {failure}")), wide("Doorman"));
    let style = MB_TOPMOST | MB_ICONWARNING | MB_SETFOREGROUND;
    // SAFETY: both texts end in a zero and outlive the call.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), style) };
}

#[cfg(test)]
mod tests {
    use super::{
        super::testing::{choice, in_time, one_at_a_time, wait_for},
        *,
    };
    use doorman::launch;
    use std::{ptr::null_mut, thread};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, FindWindowW, GWL_EXSTYLE, GetForegroundWindow, GetWindowLongW, IsWindow,
        PostMessageW, WM_CLOSE, WS_EX_TOPMOST,
    };

    /// Close the box once it shows `text` and a sign, where it is seen.
    /// Whether it went away.
    fn dismiss(text: &str) -> bool {
        // The class Windows gives its boxes.
        let (class, title, label) = (wide("#32770"), wide("Doorman"), wide("Static"));
        let text = wide(text);
        // SAFETY: the texts end in a zero and outlive the calls.
        let shown = wait_for(|| unsafe {
            let shown = FindWindowW(class.as_ptr(), title.as_ptr());
            let has = |text: &[u16]| {
                !FindWindowExW(shown, null_mut(), label.as_ptr(), text.as_ptr()).is_null()
            };
            // Right after a picker closed, Windows may do only the second.
            let on_top = GetWindowLongW(shown, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0;
            let in_front = GetForegroundWindow() == shown;
            // The sign is a label too, without text.
            let ready = !shown.is_null() && (on_top || in_front) && has(&text) && has(&[0]);
            ready.then_some(shown)
        });
        // Again until it is gone: one that is still opening can miss it.
        // SAFETY: takes any window, also one that is gone.
        let closed = |shown| unsafe {
            PostMessageW(shown, WM_CLOSE, 0, 0);
            (IsWindow(shown) == 0).then_some(())
        };
        shown.is_some_and(|shown| wait_for(|| closed(shown)).is_some())
    }

    #[test]
    fn says_what_failed_until_dismissed() {
        let _alone = one_at_a_time();
        let gone = choice("Gone", "/nonexistent");
        let failure = launch::open_row_then(&gone, "https://x.y", |_| ()).unwrap_err();
        let text = format!("Doorman {failure}");
        let dismissed = thread::spawn(move || dismiss(&text));
        in_time(|| show_failure(&failure));
        assert!(dismissed.join().unwrap());
    }
}
