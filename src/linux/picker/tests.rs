//! Drives a real picker window and checks what it opens.

use super::*;
use crate::linux::testing::{application, choice};
use doorman::choice::Target;
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    thread,
    time::Duration,
};

/// A choice that writes the URL it is given into `file`.
fn recording(title: &str, file: &Path) -> Choice {
    let script = format!("printf %s \"$0\" > '{}'", file.display());
    let mut choice = choice(title, None);
    choice.target = Target::Run {
        program: "/bin/sh".into(),
        args: vec!["-c".into(), script],
    };
    choice
}

struct Shown {
    picker: Rc<Picker>,
    finished: Rc<Cell<bool>>,
    /// Where each of the two choices records the URL.
    opened: [PathBuf; 2],
}

fn shown(test: &str) -> Shown {
    let file = |n| std::env::temp_dir().join(format!("doorman-{test}-{n}-{}", std::process::id()));
    let opened = [file(1), file(2)];
    let choices = vec![recording("Home", &opened[0]), recording("Work", &opened[1])];
    let finished = Rc::new(Cell::new(false));
    let done = finished.clone();
    let url = "https://x.example".into();
    let picker = show(&application(), url, choices, move || done.set(true));
    Shown {
        picker,
        finished,
        opened,
    }
}

/// What a launched choice recorded, waiting for its process to write it.
fn recorded(file: &Path) -> String {
    for _ in 0..200 {
        match fs::read_to_string(file) {
            Ok(url) if !url.is_empty() => {
                fs::remove_file(file).unwrap();
                return url;
            }
            _ => thread::sleep(Duration::from_millis(10)),
        }
    }
    panic!("nothing was opened");
}

#[gtk::test]
fn return_opens_the_first_row_matching_what_was_typed() {
    let shown = shown("typed");
    shown.picker.search.set_text("wor");
    shown.picker.search.emit_activate();
    assert_eq!(recorded(&shown.opened[1]), "https://x.example");
    assert!(shown.finished.get() && !shown.opened[0].exists());
}

#[gtk::test]
fn return_with_nothing_matching_keeps_the_picker_up() {
    let shown = shown("nothing");
    shown.picker.search.set_text("zzz");
    shown.picker.search.emit_activate();
    assert!(!shown.finished.get());
    shown.picker.window.close();
}

#[gtk::test]
fn a_clicked_row_opens_its_choice() {
    let shown = shown("click");
    let list = shown.picker.rows.widget();
    let second = list.row_at_index(1).unwrap();
    list.emit_by_name::<()>("row-activated", &[&second]);
    assert_eq!(recorded(&shown.opened[1]), "https://x.example");
}

#[gtk::test]
fn arrows_move_the_highlight_and_a_shortcut_opens_its_row() {
    let shown = shown("keys");
    let press = |key, modifiers| shown.picker.press(key, modifiers);
    let plain = gdk::ModifierType::empty();
    press(gdk::Key::Down, plain);
    press(gdk::Key::Down, plain);
    assert_eq!(shown.picker.rows.highlighted_choice(), Some(1));
    press(gdk::Key::Up, plain);
    assert_eq!(shown.picker.rows.highlighted_choice(), Some(0));
    assert_eq!(press(gdk::Key::a, plain), glib::Propagation::Proceed);
    press(gdk::Key::_2, gdk::ModifierType::CONTROL_MASK);
    assert_eq!(recorded(&shown.opened[1]), "https://x.example");
}

#[gtk::test]
fn escape_closes_without_opening_anything() {
    let shown = shown("escape");
    shown
        .picker
        .press(gdk::Key::Escape, gdk::ModifierType::empty());
    assert!(shown.finished.get() && !shown.opened.iter().any(|f| f.exists()));
}

#[gtk::test]
fn a_browser_that_cannot_start_still_closes_the_picker() {
    let mut broken = choice("Gone", None);
    let (program, args) = ("/nonexistent/browser".into(), vec![]);
    broken.target = Target::Run { program, args };
    let finished = Rc::new(Cell::new(false));
    let done = finished.clone();
    let url = "https://x.example".into();
    let picker = show(&application(), url, vec![broken], move || done.set(true));
    picker.search.emit_activate();
    assert!(finished.get());
}

#[gtk::test]
fn a_dropped_row_takes_the_new_place_and_the_order_is_kept() {
    static KEPT: Mutex<String> = Mutex::new(String::new());
    let shown = shown("dropped");
    shown.picker.keep_order.set(|choices| {
        *KEPT.lock().unwrap() = choices.iter().map(Choice::title).collect();
    });
    let list = shown.picker.rows.widget();
    while list.width() == 0 {
        glib::MainContext::default().iteration(true);
    }
    let controllers = list.observe_controllers();
    let mut found = (0..controllers.n_items()).filter_map(|i| controllers.item(i));
    let target = found
        .find_map(|c| c.downcast::<gtk::DropTarget>().ok())
        .unwrap();
    let value = glib::BoxedValue(1u32.to_value());
    assert!(target.emit_by_name::<bool>("drop", &[&value, &0f64, &1f64]));
    assert_eq!(*KEPT.lock().unwrap(), "WorkHome");
    // A row that is gone moves nothing.
    shown.picker.move_row(5, 0);
    shown.picker.search.emit_activate();
    assert_eq!(recorded(&shown.opened[1]), "https://x.example");
}
