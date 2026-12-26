//! A picker on the screen, driven from outside as Windows does.

use super::*;
use crate::windows::testing::{
    in_time,
    on_screen::{
        corner, is_highlighted, is_on_top_and_out_of_the_taskbar, painted_picker, picker_on_screen,
        post, press, size, type_text,
    },
    one_at_a_time, wait_for,
};
use std::thread;
use windows_sys::Win32::UI::{
    Input::KeyboardAndMouse::GetFocus,
    WindowsAndMessaging::{GCLP_HCURSOR, GetClassLongPtrW, PostQuitMessage},
};

#[test]
fn paints_the_rows_and_follows_the_keys() {
    let _alone = one_at_a_time();
    let user = thread::spawn(|| {
        let window = painted_picker();
        // SAFETY: takes any window.
        let arrow = unsafe { GetClassLongPtrW(window, GCLP_HCURSOR) };
        assert_ne!(arrow, 0, "the pointer stays as it was over the last window");
        press(window, VK_DOWN);
        wait_for(|| is_highlighted(window, 1).then_some(())).expect("did not move");
        post(window, WM_KEYDOWN, VK_RETURN.into());
    });
    let (row, window) =
        in_time(|| ask("https://x.y", &mut rows(), None, &by_the_user)).expect("no row was picked");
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
fn stays_on_top_and_out_of_the_taskbar() {
    let _alone = one_at_a_time();
    let user = thread::spawn(|| {
        let window = painted_picker();
        let does = is_on_top_and_out_of_the_taskbar(window);
        press(window, VK_ESCAPE);
        does
    });
    in_time(|| ask("https://x.y", &mut rows(), None, &by_the_user));
    assert!(user.join().unwrap());
}

#[test]
fn ends_without_an_answer_when_windows_ends_the_program() {
    let _alone = one_at_a_time();
    let mut choices = rows();
    let picker = Picker::new("https://x.y", &mut choices, &by_the_user);
    // SAFETY: takes a number.
    unsafe { PostQuitMessage(0) };
    in_time(|| {
        picker
            .window
            .run(&picker, None, || picker.answer.get().is_some())
    });
    assert_eq!(picker.answer.get(), None);
}

#[test]
fn stays_up_when_a_browser_takes_the_keyboard() {
    let _alone = one_at_a_time();
    let user = thread::spawn(|| {
        let window = painted_picker();
        post(window, WM_ACTIVATE, WA_INACTIVE);
        post(window, WM_KEYDOWN, VK_DOWN.into());
        // By then it was told to take the keyboard back.
        wait_for(|| is_highlighted(window, 1).then_some(())).expect("it is gone");
        post(window, WM_KEYDOWN, VK_RETURN.into());
    });
    let picked = in_time(|| ask("https://x.y", &mut rows(), None, &|| true));
    assert_eq!(picked.map(|(row, _)| row), Some(1));
    user.join().unwrap();
}

/// How wide and tall a picker with `rows` is.
fn size_with(rows: usize) -> (i32, i32) {
    let layout = Layout::new(crate::windows::screen::with_pointer().dpi, rows);
    (layout.width(), layout.height())
}

#[test]
fn typing_leaves_the_rows_that_match_and_return_opens_the_first() {
    let _alone = one_at_a_time();
    let user = thread::spawn(|| {
        let window = painted_picker();
        let before = corner(window);
        assert_eq!(size(window), size_with(3));
        type_text(window, "tHr");
        wait_for(|| (size(window) == size_with(1)).then_some(())).expect("other rows are there");
        assert_eq!(corner(window), before);
        press(window, VK_RETURN);
    });
    let picked = in_time(|| ask("https://x.y", &mut rows(), None, &by_the_user));
    assert_eq!(picked.map(|(row, _)| row), Some(2));
    user.join().unwrap();
}

#[test]
fn return_with_nothing_matching_leaves_it_up_to_search_again() {
    let _alone = one_at_a_time();
    let user = thread::spawn(|| {
        let window = painted_picker();
        let backspace = "\u{8}";
        type_text(window, "x");
        wait_for(|| (size(window) == size_with(0)).then_some(())).expect("all rows are there");
        press(window, VK_RETURN);
        type_text(window, backspace);
        wait_for(|| (size(window) == size_with(3)).then_some(())).expect("the rows are gone");
        press(window, VK_RETURN);
    });
    let picked = in_time(|| ask("https://x.y", &mut rows(), None, &by_the_user));
    assert_eq!(picked.map(|(row, _)| row), Some(0));
    user.join().unwrap();
}

#[test]
fn the_search_has_the_keys_when_the_picker_has_the_keyboard() {
    let _alone = one_at_a_time();
    let mut choices = rows();
    let picker = Picker::new("https://x.y", &mut choices, &by_the_user);
    assert!(picker.handle(WM_SETFOCUS, 0, 0));
    // SAFETY: takes nothing.
    let focused = unsafe { GetFocus() };
    post(focused, WM_CHAR, 'o'.into());
    for _ in queued_for(focused) {}
    assert_eq!(picker.window.search.text(), "o");
}

/// Bring `window` what waits for it, as many as there are.
fn queued_for(window: windows_sys::Win32::Foundation::HWND) -> impl Iterator<Item = ()> {
    let mut message = MSG::default();
    iter::from_fn(move || {
        // SAFETY: a message to write to, brought as it came.
        unsafe {
            (PeekMessageW(&mut message, window, 0, 0, PM_REMOVE) != 0).then(|| {
                windows_sys::Win32::UI::WindowsAndMessaging::DispatchMessageW(&message);
            })
        }
    })
}
