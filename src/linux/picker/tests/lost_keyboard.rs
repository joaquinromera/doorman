//! The keyboard, which a browser just given a link takes from the next picker.
//! Under weston no window ever has it, so these tests only announce its loss.

use super::*;
use std::time::Instant;

/// Whether one of the rows `picker` knows of is to blame for a keyboard lost
/// `seconds` from now, when one blamed until now has settled.
fn has_one_to_blame(picker: &Picker, seconds: u64) -> bool {
    let loss = Instant::now() + Duration::from_secs(seconds);
    picker.launches.blame_one(loss)
}

#[gtk::test]
fn a_picked_browser_may_take_the_keyboard_from_the_next_picker() {
    let shown = shown("picked");
    shown.picker.open(Some(0));
    assert_eq!(recorded(&shown.opened[0]), "https://x.example");
    // A picker that is gone loses the keyboard too, which is no browser's
    // doing.
    shown.picker.window.notify("is-active");
    assert!(has_one_to_blame(&shown.picker, 1));
    assert!(!has_one_to_blame(&shown.picker, 2));
}

#[gtk::test]
fn a_dismissed_picker_or_a_browser_that_cannot_start_takes_no_keyboard() {
    let shown = shown("none-started");
    let (program, args) = ("/nonexistent/browser".into(), vec![]);
    shown.picker.choices.borrow_mut()[0].target = Target::Run { program, args };
    shown.picker.open(Some(0));
    shown.picker.window.close();
    assert!(!has_one_to_blame(&shown.picker, 1));
}

#[gtk::test]
fn a_picker_that_loses_the_keyboard_looks_for_a_launch_to_blame() {
    let picker = shown("listens").picker;
    picker.launches.add("a", Instant::now());
    // That it then asks for the keyboard does not show here: `present`
    // changes nothing on a window that is up. TESTING.md says how to check.
    picker.window.notify("is-active");
    assert!(!has_one_to_blame(&picker, 1));
    picker.window.close();
}
