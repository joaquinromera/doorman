//! A picker on the screen, driven from outside as Windows does.

use super::*;
use crate::windows::testing::{
    in_time,
    on_screen::{is_highlighted, painted_picker, picker_on_screen, post},
    one_at_a_time, wait_for,
};
use std::thread;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GCLP_HCURSOR, GetClassLongPtrW, PostQuitMessage,
};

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
    let (row, window) =
        in_time(|| ask("https://x.y", &rows(), None, &by_the_user)).expect("no row was picked");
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
    let picker = Picker::new("https://x.y", &choices, &by_the_user);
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
    let picked = in_time(|| ask("https://x.y", &rows(), None, &|| true));
    assert_eq!(picked.map(|(row, _)| row), Some(1));
    user.join().unwrap();
}
