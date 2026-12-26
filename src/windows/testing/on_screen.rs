//! The picker or message box a test has on the screen, looked at and driven from outside.

use super::{Canvas, wait_for};
use crate::windows::{layout::Layout, screen, wide, window::CLASS};
use std::{collections::HashSet, iter, process, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{COLORREF, HWND, RECT, WPARAM},
    Graphics::Gdi::{BitBlt, COLOR_HIGHLIGHT, GetDC, GetPixel, GetSysColor, ReleaseDC, SRCCOPY},
    UI::Input::KeyboardAndMouse::VIRTUAL_KEY,
    UI::WindowsAndMessaging::{
        FindWindowExW, FindWindowW, GWL_EXSTYLE, GetClientRect, GetForegroundWindow,
        GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, IsWindow, IsWindowVisible,
        PostMessageW, WM_CHAR, WM_CLOSE, WM_KEYDOWN, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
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

pub fn is_on_top_and_out_of_the_taskbar(window: HWND) -> bool {
    // SAFETY: takes any window.
    let style = unsafe { GetWindowLongW(window, GWL_EXSTYLE) } as u32;
    style & WS_EX_TOPMOST != 0 && style & WS_EX_TOOLWINDOW != 0
}

pub fn picker_on_screen() -> Option<HWND> {
    // SAFETY: takes any window, also one that is gone.
    pickers().find(|&window| unsafe { IsWindowVisible(window) } != 0)
}

/// Whether the row at `position` of `window` is filled as highlighted. Read
/// from the screen, as a user would: reading a window that is just coming up
/// can cost it what it has painted.
pub fn is_highlighted(window: HWND, position: i32) -> bool {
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

/// The colors on the screen in `area` of `window`.
pub fn colors_in(window: HWND, area: RECT) -> HashSet<COLORREF> {
    let (left, top) = corner(window);
    let canvas = Canvas::new(area.right, area.bottom);
    // SAFETY: what is taken is given back.
    unsafe {
        let screen = GetDC(null_mut());
        BitBlt(
            canvas.dc,
            0,
            0,
            area.right,
            area.bottom,
            screen,
            left,
            top,
            SRCCOPY,
        );
        ReleaseDC(null_mut(), screen);
    }
    canvas.colors(area)
}

/// The picker, once it shows and has painted its first row highlighted.
pub fn painted_picker() -> HWND {
    let painted = || picker_on_screen().filter(|&window| is_highlighted(window, 0));
    wait_for(painted).expect("no picker came up")
}

/// Have Windows bring `window` a message, as it brings keys: in turn.
pub fn post(window: HWND, message: u32, wparam: u32) {
    // SAFETY: a message that carries at most a number.
    unsafe { PostMessageW(window, message, wparam as WPARAM, 0) };
}

/// The search field of the picker `window`, which gets the user's keys.
fn search_field(window: HWND) -> HWND {
    let class = wide("EDIT");
    // SAFETY: `class` ends in a zero and outlives the call.
    let field = unsafe { FindWindowExW(window, null_mut(), class.as_ptr(), std::ptr::null()) };
    assert!(!field.is_null(), "no search field");
    field
}

/// Type `text` in the picker `window`.
pub fn type_text(window: HWND, text: &str) {
    let field = search_field(window);
    text.encode_utf16()
        .for_each(|unit| post(field, WM_CHAR, unit.into()));
}

/// Press `key`, one that is not text, in the picker `window`.
pub fn press(window: HWND, key: VIRTUAL_KEY) {
    post(search_field(window), WM_KEYDOWN, key.into());
}

/// Where the top left corner of `window` is.
pub fn corner(window: HWND) -> (i32, i32) {
    let mut place = RECT::default();
    // SAFETY: a rectangle to write to.
    unsafe { GetWindowRect(window, &mut place) };
    (place.left, place.top)
}

/// How wide and tall `window` is within its frame, if it has one.
pub fn size(window: HWND) -> (i32, i32) {
    let mut area = RECT::default();
    // SAFETY: a rectangle to write to.
    unsafe { GetClientRect(window, &mut area) };
    (area.right, area.bottom)
}

/// Close the message box once it shows `text` and a sign, where it is seen.
/// Whether it went away.
pub fn dismiss_box(text: &str) -> bool {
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
