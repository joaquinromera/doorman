//! Drives a real picker window and checks what it opens.

use super::*;
use crate::linux::testing::{application, choice, wait_for_layout};
use doorman::{choice::Target, launch};
use gtk::glib::translate::IntoGlib;
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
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

/// A picker with no link opened before it.
fn show_alone(choices: Vec<Choice>, on_finish: impl Fn() + 'static) -> Rc<Picker> {
    let url = "https://x.example";
    let on_pick = |row: &Choice| launch::open_row_then(row, url, |_| ());
    show(
        &application(),
        url,
        choices,
        Rc::default(),
        on_pick,
        on_finish,
    )
}

fn shown(test: &str) -> Shown {
    let file = |n| std::env::temp_dir().join(format!("doorman-{test}-{n}-{}", std::process::id()));
    let opened = [file(1), file(2)];
    let choices = vec![recording("Home", &opened[0]), recording("Work", &opened[1])];
    let finished = Rc::new(Cell::new(false));
    let done = finished.clone();
    let picker = show_alone(choices, move || done.set(true));
    Shown {
        picker,
        finished,
        opened,
    }
}

/// The controllers of one kind that listen on `widget`.
fn controllers<T: IsA<glib::Object>>(widget: &impl IsA<gtk::Widget>) -> impl Iterator<Item = T> {
    let all = widget.observe_controllers();
    let nth = move |i| all.item(i);
    (0..).map_while(nth).filter_map(|c| c.downcast::<T>().ok())
}

/// The middle of the handle of the row at `position`, in the list's own
/// coordinates.
fn handle_at(list: &gtk::ListBox, position: i32) -> gtk::graphene::Point {
    let row = list.row_at_index(position).unwrap().child().unwrap();
    let handle = row.last_child().unwrap();
    handle.compute_bounds(list).unwrap().center()
}

/// What a drag that starts at `at` in the list carries: a choice's index.
fn grab(list: &gtk::ListBox, at: gtk::graphene::Point) -> glib::Value {
    let source = controllers::<gtk::DragSource>(list).next().unwrap();
    let at: [&dyn ToValue; 2] = [&f64::from(at.x()), &f64::from(at.y())];
    let carried = source.emit_by_name::<Option<gdk::ContentProvider>>("prepare", &at);
    carried.unwrap().value(glib::Type::U32).unwrap()
}

/// Press `key` as the window gets it, through the picker's key controller.
/// Whether the picker took it.
fn press_in_window(picker: &Picker, key: gdk::Key, modifiers: gdk::ModifierType) -> bool {
    let ours = controllers::<gtk::EventController>(&picker.window)
        .find(|c| c.name().as_deref() == Some(events::KEYS))
        .expect("the window listens to keys");
    let args: [&dyn ToValue; 3] = [&key.into_glib(), &0u32, &modifiers];
    ours.emit_by_name::<bool>("key-pressed", &args)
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
    let press = |key, modifiers| press_in_window(&shown.picker, key, modifiers);
    let plain = gdk::ModifierType::empty();
    press(gdk::Key::Down, plain);
    press(gdk::Key::Down, plain);
    assert_eq!(shown.picker.rows.highlighted_choice(), Some(1));
    press(gdk::Key::Up, plain);
    assert_eq!(shown.picker.rows.highlighted_choice(), Some(0));
    assert!(
        !press(gdk::Key::a, plain),
        "a letter goes to the search field"
    );
    press(gdk::Key::_2, gdk::ModifierType::CONTROL_MASK);
    assert_eq!(recorded(&shown.opened[1]), "https://x.example");
}

#[gtk::test]
fn escape_closes_without_opening_anything() {
    let shown = shown("escape");
    press_in_window(&shown.picker, gdk::Key::Escape, gdk::ModifierType::empty());
    assert!(shown.finished.get() && !shown.opened.iter().any(|f| f.exists()));
}

mod ctrl_0;
mod dragged_row;
mod empty_list;
mod failed_row;
mod long_names;
mod lost_keyboard;
mod many_rows;
mod ten_rows;
