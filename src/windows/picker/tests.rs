use super::{
    super::testing::{choice, one_at_a_time},
    *,
};
use std::{iter, ptr::null_mut};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MSG, PM_REMOVE, PeekMessageW, WA_ACTIVE, WM_MOUSEMOVE, WM_NULL,
};

/// Three rows, at 100% or whatever the screen has.
fn rows() -> Vec<Choice> {
    ["One", "Two", "Three"]
        .map(|title| choice(title, "whoami.exe"))
        .into()
}

/// Stands for no browser having come: the user went to the other window.
fn by_the_user() -> bool {
    false
}

/// What a picker with `choices` ends with when it was seen and is told
/// `messages`. None while it goes on.
fn answer_to(choices: &[Choice], messages: &[(u32, u32)]) -> Option<Option<usize>> {
    let picker = Picker::new("https://x.y", choices, &by_the_user);
    picker.seen.set(true);
    for (message, wparam) in messages {
        picker.handle(*message, *wparam as WPARAM, 0);
    }
    picker.answer.get()
}

fn key(key: VIRTUAL_KEY) -> (u32, u32) {
    (WM_KEYDOWN, key.into())
}

#[test]
fn return_opens_the_highlighted_row() {
    let (down, up, enter) = (key(VK_DOWN), key(VK_UP), key(VK_RETURN));
    let answer = |keys: &[_]| answer_to(&rows(), keys);
    assert_eq!(answer(&[down, up]), None);
    assert_eq!(answer(&[enter]), Some(Some(0)));
    assert_eq!(answer(&[down, down, up, enter]), Some(Some(1)));
}

#[test]
fn escape_closing_and_another_window_cancel() {
    let away = (WM_ACTIVATE, WA_INACTIVE);
    for message in [key(VK_ESCAPE), (WM_CLOSE, 0), away] {
        assert_eq!(answer_to(&rows(), &[message]), Some(None));
        let after = [key(VK_RETURN), message];
        assert_eq!(answer_to(&rows(), &after), Some(Some(0)), "it was over");
    }
    assert_eq!(answer_to(&rows(), &[(WM_ACTIVATE, WA_ACTIVE)]), None);
}

#[test]
fn stays_when_it_loses_the_keyboard_before_it_was_seen() {
    // Painting it takes the keyboard, which another test may be using.
    let _alone = one_at_a_time();
    let choices = rows();
    let picker = Picker::new("https://x.y", &choices, &by_the_user);
    assert!(picker.handle(WM_ACTIVATE, WA_INACTIVE as WPARAM, 0));
    assert_eq!(picker.answer.get(), None);
    picker.paint();
    picker.handle(WM_ACTIVATE, WA_INACTIVE as WPARAM, 0);
    assert_eq!(picker.answer.get(), Some(None));
}

/// The messages waiting for this thread.
fn queued() -> impl Iterator<Item = u32> {
    let mut message = MSG::default();
    iter::from_fn(move || {
        // SAFETY: a message to write to; no window stands for all those of
        // this thread.
        let any = unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) } != 0;
        any.then_some(message.message)
    })
}

/// Windows brings some messages past the queue, which does not end the wait
/// for what is in it.
#[test]
fn puts_a_message_in_the_queue_once_it_is_over() {
    let choices = rows();
    let picker = Picker::new("https://x.y", &choices, &by_the_user);
    assert!(!queued().any(|message| message == WM_NULL));
    picker.handle(WM_CLOSE, 0, 0);
    assert!(queued().any(|message| message == WM_NULL));
}

#[test]
fn return_opens_nothing_without_rows() {
    assert_eq!(answer_to(&[], &[key(VK_RETURN)]), None);
    assert_eq!(answer_to(&[], &[key(VK_ESCAPE)]), Some(None));
}

#[test]
fn a_key_held_since_before_neither_opens_nor_cancels() {
    let choices = rows();
    let picker = Picker::new("https://x.y", &choices, &by_the_user);
    for key in [VK_RETURN, VK_ESCAPE] {
        assert!(picker.handle(WM_KEYDOWN, key.into(), HELD_ON | 1));
    }
    assert_eq!(picker.answer.get(), None);
    // An arrow held down goes on moving.
    picker.handle(WM_KEYDOWN, VK_DOWN.into(), HELD_ON | 1);
    picker.handle(WM_KEYDOWN, VK_RETURN.into(), 1);
    assert_eq!(picker.answer.get(), Some(Some(1)));
}

#[test]
fn leaves_to_windows_what_it_does_not_know() {
    let choices = rows();
    let picker = Picker::new("https://x.y", &choices, &by_the_user);
    assert!(!picker.handle(WM_MOUSEMOVE, 0, 0));
    assert!(!picker.handle(WM_KEYDOWN, 0x41, 0));
    assert!(picker.handle(WM_KEYDOWN, VK_DOWN.into(), 0));
    assert!(picker.handle(WM_ERASEBKGND, 0, 0));
}

/// The middle of the row at `position` as a message packs it, or a point
/// left of all of them.
fn place(picker: &Picker, position: Option<i32>) -> LPARAM {
    let row = picker.layout.row(position.unwrap_or(0));
    let x = position.map_or(-5, |_| (row.left + row.right) / 2);
    let y = (row.top + row.bottom) / 2;
    ((y << 16) | (x & 0xFFFF)) as LPARAM
}

/// What a picker ends with when the button goes down at one row and up at
/// another.
fn clicked(down: Option<i32>, up: Option<i32>) -> Option<Option<usize>> {
    let choices = rows();
    let picker = Picker::new("https://x.y", &choices, &by_the_user);
    picker.handle(WM_LBUTTONDOWN, 0, place(&picker, down));
    picker.handle(WM_LBUTTONUP, 0, place(&picker, up));
    picker.answer.get()
}

#[test]
fn a_click_opens_the_row_it_started_and_ended_on() {
    assert_eq!(clicked(Some(2), Some(2)), Some(Some(2)));
    assert_eq!(clicked(Some(2), Some(1)), None);
    assert_eq!(clicked(None, Some(0)), None);
    assert_eq!(clicked(None, None), None);
}

mod shown;

#[test]
fn a_browser_that_takes_the_keyboard_does_not_cancel_but_gives_it_back() {
    let _alone = one_at_a_time();
    let choices = rows();
    let picker = Picker::new("https://x.y", &choices, &|| true);
    picker.seen.set(true);
    assert!(picker.handle(WM_ACTIVATE, WA_INACTIVE as WPARAM, 0));
    assert_eq!(picker.answer.get(), None);
    assert!(queued().any(|message| message == TAKE_KEYBOARD));
    assert!(picker.handle(TAKE_KEYBOARD, 0, 0));
}
