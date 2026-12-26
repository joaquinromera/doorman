//! A picker on the screen, driven from outside as Windows does.

use super::*;
use crate::windows::{
    testing::{in_time, one_at_a_time, wait_for},
    wide,
    window::CLASS,
};
use std::{process, thread};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{COLOR_HIGHLIGHT, GetDC, GetPixel, GetSysColor, ReleaseDC},
    UI::WindowsAndMessaging::{
        FindWindowExW, GCLP_HCURSOR, GetClassLongPtrW, GetWindowRect, GetWindowThreadProcessId,
        IsWindowVisible, PostMessageW, PostQuitMessage,
    },
};

/// The pickers of these tests, shown or not. One the user has up is another
/// program's.
fn pickers() -> impl Iterator<Item = HWND> {
    let class = wide(CLASS);
    let next = move |after: HWND| {
        // SAFETY: `class` ends in a zero and outlives the call.
        let next = unsafe { FindWindowExW(null_mut(), after, class.as_ptr(), std::ptr::null()) };
        (!next.is_null()).then_some(next)
    };
    let all = iter::successors(next(null_mut()), move |&window| next(window));
    all.filter(|&window| {
        let mut owner = 0;
        // SAFETY: a number to write to.
        unsafe { GetWindowThreadProcessId(window, &mut owner) };
        owner == process::id()
    })
}

fn picker_on_screen() -> Option<HWND> {
    // SAFETY: takes any window, also one that is gone.
    pickers().find(|&window| unsafe { IsWindowVisible(window) } != 0)
}

/// Whether the row at `position` of `window` is filled as highlighted. Read
/// from the screen, as a user would: reading a window that is just coming up
/// can cost it what it has painted.
fn is_highlighted(window: HWND, position: i32) -> bool {
    let row = Layout::new(screen::with_pointer().dpi, 3).row(position);
    let mut place = RECT::default();
    // SAFETY: a rectangle to write to, and what is taken is given back.
    unsafe {
        GetWindowRect(window, &mut place);
        let screen = GetDC(null_mut());
        let color = GetPixel(screen, place.left + row.left + 1, place.top + row.top + 1);
        ReleaseDC(null_mut(), screen);
        color == GetSysColor(COLOR_HIGHLIGHT)
    }
}

/// The picker, once it shows and has painted its first row highlighted.
fn painted_picker() -> HWND {
    let painted = || picker_on_screen().filter(|&window| is_highlighted(window, 0));
    wait_for(painted).expect("no picker came up")
}

/// Have Windows bring `window` a message, as it brings keys: in turn.
fn post(window: HWND, message: u32, wparam: u32) {
    // SAFETY: a message that carries at most a number.
    unsafe { PostMessageW(window, message, wparam as WPARAM, 0) };
}

#[test]
fn paints_the_rows_and_follows_the_keys() {
    let _alone = one_at_a_time();
    let user = thread::spawn(|| {
        let window = painted_picker();
        // SAFETY: takes any window.
        let arrow = unsafe { GetClassLongPtrW(window, GCLP_HCURSOR) };
        assert_ne!(arrow, 0, "the pointer stays as it was over the last window");
        post(window, WM_KEYDOWN, VK_DOWN.into());
        wait_for(|| is_highlighted(window, 1).then_some(())).expect("did not move");
        post(window, WM_KEYDOWN, VK_RETURN.into());
    });
    let (row, window) = in_time(|| ask("https://x.y", &rows())).expect("no row was picked");
    assert_eq!(row, 1);
    assert!(
        picker_on_screen().is_some(),
        "gone before the browser starts"
    );
    drop(window);
    user.join().unwrap();
    assert!(picker_on_screen().is_none(), "it is still there");
}

#[test]
fn ends_without_an_answer_when_windows_ends_the_program() {
    let _alone = one_at_a_time();
    let choices = rows();
    let picker = Picker::new("https://x.y", &choices);
    // SAFETY: takes a number.
    unsafe { PostQuitMessage(0) };
    in_time(|| picker.window.run(&picker, || picker.answer.get().is_some()));
    assert_eq!(picker.answer.get(), None);
}
