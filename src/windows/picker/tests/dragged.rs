//! Rows dragged by their handle.

use super::*;
use std::sync::{Mutex, MutexGuard};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetCapture;

/// What was saved last, as the titles in order. Held along with the pointer,
/// which one window can have.
static KEPT: Mutex<String> = Mutex::new(String::new());

fn titles(choices: &[Choice]) -> String {
    choices.iter().map(Choice::title).collect()
}

fn kept() -> String {
    KEPT.lock().unwrap().clone()
}

/// A picker with a row for each letter of `titles`, room for `fitting`, and
/// nothing saved yet. Whatever takes its keyboard is a browser.
fn with_picker(titles_of_rows: &str, fitting: usize, drag: impl FnOnce(&Picker)) {
    let _alone: MutexGuard<()> = one_at_a_time();
    KEPT.lock().unwrap().clear();
    let letters = titles_of_rows.chars();
    let mut choices: Vec<_> = letters.map(|c| choice(&c.to_string(), "x")).collect();
    let picker = Picker::new("https://x.y", &mut choices, &|| true);
    picker.keep_order.set(|choices| {
        *KEPT.lock().unwrap() = titles(choices);
    });
    let rows = picker.rows.borrow().view.rows();
    picker.rows.borrow_mut().view = View::new(rows, fitting);
    let layout = picker.layout.get().with_rows(fitting.min(rows));
    picker.layout.set(layout);
    drag(&picker);
}

/// The middle of the handle of the row at `place` in view, as a message
/// packs it; past the first or the last, as far above or below them.
fn handle(picker: &Picker, place: i32) -> LPARAM {
    let layout = picker.layout.get();
    let row = layout.row(place);
    let (x, y) = (row.right - layout.scaled(20), (row.top + row.bottom) / 2);
    ((y << 16) | (x & 0xFFFF)) as LPARAM
}

fn order(picker: &Picker) -> String {
    titles(picker.rows.borrow().choices())
}

fn highlighted(picker: &Picker) -> Option<usize> {
    picker.rows.borrow().view.highlighted()
}

#[test]
fn a_row_follows_the_pointer_and_the_order_is_kept_once_it_is_put_down() {
    with_picker("ABCD", 4, |picker| {
        picker.handle(WM_LBUTTONDOWN, 0, handle(picker, 0));
        assert_eq!(highlighted(picker), Some(0));
        // SAFETY: takes nothing.
        assert!(
            !unsafe { GetCapture() }.is_null(),
            "it can lose the pointer"
        );
        picker.handle(WM_MOUSEMOVE, 0, handle(picker, 1));
        assert_eq!(
            (order(picker).as_str(), highlighted(picker)),
            ("BACD", Some(1))
        );
        // Wherever the pointer is left or right of it.
        picker.handle(WM_MOUSEMOVE, 0, handle(picker, 2) & !0xFFFF);
        assert_eq!((order(picker).as_str(), kept().as_str()), ("BCAD", ""));
        picker.handle(WM_LBUTTONUP, 0, handle(picker, 2));
        assert_eq!(kept(), "BCAD");
        // SAFETY: takes nothing.
        assert!(unsafe { GetCapture() }.is_null());
        picker.handle(WM_MOUSEMOVE, 0, handle(picker, 0));
        assert_eq!(order(picker), "BCAD", "it still follows");
        assert_eq!(picker.answer.get(), None, "it was opened");
        picker.handle(WM_KEYDOWN, VK_RETURN.into(), 0);
        assert_eq!(picker.answer.get(), Some(Some(2)), "A, where it is now");
    });
}

#[test]
fn a_click_on_a_handle_highlights_the_row_and_neither_opens_nor_saves() {
    with_picker("ABC", 3, |picker| {
        picker.handle(WM_LBUTTONDOWN, 0, handle(picker, 1));
        picker.handle(WM_LBUTTONUP, 0, handle(picker, 1));
        assert_eq!(highlighted(picker), Some(1));
        assert_eq!((picker.answer.get(), kept().as_str()), (None, ""));
    });
}

#[test]
fn a_row_dragged_away_and_back_saves_nothing() {
    with_picker("ABC", 3, |picker| {
        picker.handle(WM_LBUTTONDOWN, 0, handle(picker, 0));
        picker.handle(WM_MOUSEMOVE, 0, handle(picker, 2));
        picker.handle(WM_MOUSEMOVE, 0, handle(picker, 0));
        picker.handle(WM_LBUTTONUP, 0, handle(picker, 0));
        assert_eq!((order(picker).as_str(), kept().as_str()), ("ABC", ""));
    });
}

#[test]
fn a_row_held_past_the_others_moves_on_and_brings_them_in_view() {
    with_picker("ABCDE", 3, |picker| {
        let tick = || picker.handle(WM_TIMER, 1, 0);
        picker.handle(WM_LBUTTONDOWN, 0, handle(picker, 1));
        tick();
        assert_eq!(order(picker), "ABCDE", "held among the others");
        picker.handle(WM_MOUSEMOVE, 0, handle(picker, 9));
        assert_eq!(order(picker), "ACBDE", "last of those in view at once");
        tick();
        assert_eq!(order(picker), "ACDBE");
        assert_eq!(picker.rows.borrow().view.in_view(), 1..4);
        (0..3).for_each(|_| _ = tick());
        assert_eq!(order(picker), "ACDEB");
        picker.handle(WM_MOUSEMOVE, 0, handle(picker, -1));
        (0..9).for_each(|_| _ = tick());
        assert_eq!(order(picker), "BACDE");
        assert_eq!(picker.rows.borrow().view.in_view(), 0..3);
    });
}

#[test]
fn a_row_still_held_is_put_down_by_whatever_ends_the_drag() {
    let typed = (EN_CHANGE as WPARAM) << 16;
    let ends = [
        (WM_CAPTURECHANGED, 0),
        (WM_COMMAND, typed),
        (WM_CLOSE, 0),
        (WM_KEYDOWN, VK_RETURN.into()),
    ];
    for (message, detail) in ends {
        with_picker("ABC", 3, |picker| {
            picker.handle(WM_LBUTTONDOWN, 0, handle(picker, 2));
            picker.handle(WM_MOUSEMOVE, 0, handle(picker, 0));
            picker.handle(message, detail, 0);
            assert_eq!(kept(), "CAB", "{message}");
            // SAFETY: takes nothing.
            assert!(unsafe { GetCapture() }.is_null(), "{message}");
        });
    }
}

#[test]
fn a_browser_that_takes_the_keyboard_ends_the_drag_and_not_the_picker() {
    with_picker("ABC", 3, |picker| {
        picker.seen.set(true);
        picker.handle(WM_LBUTTONDOWN, 0, handle(picker, 2));
        picker.handle(WM_MOUSEMOVE, 0, handle(picker, 0));
        picker.handle(WM_ACTIVATE, WA_INACTIVE as WPARAM, 0);
        assert_eq!((kept().as_str(), picker.answer.get()), ("CAB", None));
    });
}
