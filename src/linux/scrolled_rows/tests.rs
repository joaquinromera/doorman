//! Shows real lists and checks how tall they are and what they scroll to.

use super::*;
use crate::linux::{
    height_limit::natural_height,
    testing::{row_as_tall_as, wait_for_layout, wait_until},
};

const ROW: i32 = 50;

/// A list of `count` rows, each 50 pixels tall, in rows that scroll.
fn list_of(count: i32) -> (gtk::ListBox, gtk::ScrolledWindow) {
    let list = gtk::ListBox::new();
    (0..count).for_each(|_| list.append(&tall_row()));
    let rows = scrolled(&list);
    (list, rows)
}

fn tall_row() -> gtk::ListBoxRow {
    row_as_tall_as(ROW)
}

/// Ten rows on screen, in room for three.
fn shown() -> (gtk::Window, gtk::ListBox) {
    let (list, rows) = list_of(10);
    rows.set_max_content_height(3 * ROW);
    let window = gtk::Window::builder().child(&rows).build();
    window.set_resizable(false);
    window.present();
    wait_for_layout(&list);
    (window, list)
}

fn scroll_position(list: &gtk::ListBox) -> f64 {
    list.adjustment().expect("the list scrolls").value()
}

#[gtk::test]
fn is_as_tall_as_its_rows_until_limited() {
    let (list, rows) = list_of(30);
    assert_eq!(natural_height(&rows), 30 * ROW);
    assert_eq!(natural_height(&list), 30 * ROW);
    rows.set_max_content_height(3 * ROW);
    assert_eq!(natural_height(&rows), 3 * ROW);
}

#[gtk::test]
fn is_as_wide_as_its_rows() {
    let (list, rows) = list_of(1);
    // As little as the ellipsis, and naturally more than the picker.
    let name = gtk::Label::new(Some(&"long name ".repeat(20)));
    name.set_ellipsize(gtk::pango::EllipsizeMode::End);
    list.row_at_index(0).unwrap().set_child(Some(&name));
    let width = |widget: &gtk::Widget| widget.measure(gtk::Orientation::Horizontal, -1);
    assert_eq!(width(rows.upcast_ref()), width(list.upcast_ref()));
}

#[gtk::test]
fn scrolls_only_as_far_as_shows_the_whole_row() {
    let (window, list) = shown();
    let bring = |index| {
        bring_into_view(&list, &list.row_at_index(index).unwrap());
        scroll_position(&list)
    };
    assert_eq!(bring(2), 0.0, "the third row shows already");
    assert_eq!(bring(3), 50.0, "the fourth ends up last");
    assert_eq!(bring(9), 350.0);
    assert_eq!(bring(7), 350.0);
    assert_eq!(bring(5), 250.0, "the sixth ends up first");
    window.destroy();
}

#[gtk::test]
fn scrolls_to_a_row_just_added_once_it_has_a_place() {
    let (window, list) = shown();
    let row = tall_row();
    list.append(&row);
    list.select_row(Some(&row));
    bring_into_view(&list, &row);
    assert_eq!(scroll_position(&list), 0.0, "it has no place yet");
    wait_until("the last row shows", || scroll_position(&list) == 400.0);
    // Once: the rows can be scrolled away from it.
    list.adjustment().unwrap().set_value(0.0);
    let another = tall_row();
    list.append(&another);
    wait_for_layout(&another);
    assert_eq!(scroll_position(&list), 0.0);
    window.destroy();
}

#[gtk::test]
fn stays_when_another_row_is_highlighted_before_the_layout() {
    let (window, list) = shown();
    let row = tall_row();
    list.append(&row);
    list.select_row(Some(&row));
    bring_into_view(&list, &row);
    list.select_row(list.row_at_index(0).as_ref());
    wait_for_layout(&row);
    assert_eq!(scroll_position(&list), 0.0);
    window.destroy();
}

#[gtk::test]
fn a_scrollbar_stands_beside_the_rows_only_when_more_wait() {
    let (window, list) = shown();
    let rows = list.ancestor(gtk::ScrolledWindow::static_type());
    let rows = rows.and_downcast::<gtk::ScrolledWindow>().unwrap();
    let bar = rows.vscrollbar();
    // Beside them, not over them: an overlay one fades out at rest.
    assert!(bar.is_child_visible() && list.width() + bar.width() <= rows.width());
    rows.set_max_content_height(10 * ROW);
    wait_until("all rows fit", || !bar.is_child_visible());
    window.destroy();
}
