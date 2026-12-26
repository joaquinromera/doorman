//! Saying what went wrong.

use super::wide;
use doorman::launch::NotOpened;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MB_ICONWARNING, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW,
};

/// Show why a row went nowhere, until that is dismissed.
// shortcut: a box of its own, until the picker says it in the row, as on
// Linux.
pub fn show_failure(failure: &NotOpened) {
    show(&format!("Doorman {failure}"));
}

/// Show `text` until it is dismissed.
pub fn show(text: &str) {
    let (text, title) = (wide(text), wide("Doorman"));
    let style = MB_TOPMOST | MB_ICONWARNING | MB_SETFOREGROUND;
    // SAFETY: both texts end in a zero and outlive the call.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), style) };
}

#[cfg(test)]
mod tests {
    use super::{
        super::testing::{choice, in_time, on_screen::dismiss_box, one_at_a_time},
        *,
    };
    use doorman::launch;
    use std::thread;

    #[test]
    fn says_what_failed_until_dismissed() {
        let _alone = one_at_a_time();
        let gone = choice("Gone", "/nonexistent");
        let failure = launch::open_row_then(&gone, "https://x.y", |_| ()).unwrap_err();
        let text = format!("Doorman {failure}");
        let dismissed = thread::spawn(move || dismiss_box(&text));
        in_time(|| show_failure(&failure));
        assert!(dismissed.join().unwrap());
    }
}
