//! Tests for dragging a row by its handle.

use super::*;
use crate::linux::{
    scrolled_rows::scrolled,
    testing::{row_as_tall_as, wait_for_layout, wait_until},
};
use std::{cell::Cell, rc::Rc};

/// Two rows on screen, laid out, each a title then a handle. They are set
/// in from the list's left, so a place in a row is not the same place in
/// the list.
fn shown_list() -> (gtk::Window, gtk::ListBox) {
    let list = gtk::ListBox::new();
    for title in ["Home", "Work"] {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        row.append(&gtk::Label::new(Some(title)));
        let handle = gtk::Image::from_icon_name("list-drag-handle-symbolic");
        handle.add_css_class("handle");
        row.append(&handle);
        list.append(&row);
        list.last_child().unwrap().set_margin_start(7);
    }
    let window = gtk::Window::builder().child(&list).build();
    window.present();
    wait_for_layout(&list);
    (window, list)
}

fn second_row_y(list: &gtk::ListBox) -> f64 {
    let row = list.row_at_index(1).unwrap();
    f64::from(row.compute_bounds(list).unwrap().y()) + 1.0
}

/// The middle of the second row's handle.
fn second_handle(list: &gtk::ListBox) -> (f64, f64) {
    let row = list.row_at_index(1).unwrap().child().unwrap();
    let bounds = row.last_child().unwrap().compute_bounds(list).unwrap();
    let middle = bounds.center();
    (f64::from(middle.x()), f64::from(middle.y()))
}

#[gtk::test]
fn grabs_a_row_only_by_its_handle_and_carries_what_it_is_told() {
    let (window, list) = shown_list();
    let (x, y) = second_handle(&list);
    let prepare = |x: f64, y: f64| {
        let args: [&dyn ToValue; 2] = [&x, &y];
        let source = source(&list, |position| Some(position + 10));
        source.emit_by_name::<Option<gdk::ContentProvider>>("prepare", &args)
    };
    let carried = prepare(x, y).unwrap().value(glib::Type::U32).unwrap();
    assert_eq!(carried.get::<u32>(), Ok(11));
    assert!(prepare(x, -50.0).is_none());
    assert_eq!(grabbed(&list, x, y), Some(1));
    assert_eq!(grabbed(&list, 1.0, y), None);
    window.destroy();
}

#[gtk::test]
fn carries_a_picture_of_the_row_held_where_it_was_grabbed() {
    let (window, list) = shown_list();
    let row = list.row_at_index(1).unwrap();
    let bounds = row.compute_bounds(&list).unwrap();
    // 5 pixels into the row from its left, 3 from its top.
    let (x, y) = (f64::from(bounds.x()) + 5.0, f64::from(bounds.y()) + 3.0);
    let (picture, held) = row_picture(&list, x, y).unwrap();
    assert_eq!(picture.widget(), Some(row.upcast()));
    assert_eq!(held, (5, 3));
    window.destroy();
}

#[gtk::test]
fn highlights_the_row_a_drag_is_over_until_it_leaves_or_drops() {
    let (window, list) = shown_list();
    let target = target(&list, |_, _| {});
    let move_over = |y: f64| {
        let args: [&dyn ToValue; 2] = [&0f64, &y];
        target.emit_by_name::<gdk::DragAction>("motion", &args);
    };
    let second = list.row_at_index(1).unwrap();
    let lit = || second.state_flags().contains(gtk::StateFlags::DROP_ACTIVE);
    move_over(second_row_y(&list));
    assert!(lit());
    move_over(-50.0);
    assert!(!lit(), "over no row");
    move_over(second_row_y(&list));
    target.emit_by_name::<()>("leave", &[]);
    assert!(!lit(), "after the drag left");
    move_over(second_row_y(&list));
    let args: [&dyn ToValue; 3] = [&glib::BoxedValue(0u32.to_value()), &0.0, &1.0];
    target.emit_by_name::<bool>("drop", &args);
    assert!(!lit(), "after the drop");
    window.destroy();
}

#[gtk::test]
fn reports_where_a_row_was_dropped() {
    let (window, list) = shown_list();
    let dropped = Rc::new(Cell::new(None));
    let seen = dropped.clone();
    let target = target(&list, move |from, to| seen.set(Some((from, to))));
    let drop = |value: glib::Value, y: f64| {
        let args: [&dyn ToValue; 3] = [&glib::BoxedValue(value), &0.0, &y];
        target.emit_by_name::<bool>("drop", &args)
    };
    for y in [second_row_y(&list), -50.0] {
        let args: [&dyn ToValue; 2] = [&0f64, &y];
        target.emit_by_name::<gdk::DragAction>("motion", &args);
    }
    target.emit_by_name::<()>("leave", &[]);
    assert!(!drop(0u32.to_value(), -50.0));
    assert!(drop(0u32.to_value(), second_row_y(&list)));
    assert_eq!(dropped.get(), Some((0, 1)));
    window.destroy();
}

/// Twenty rows of 50 pixels on screen, in room for four.
fn shown_scrolling_list() -> (gtk::Window, gtk::ListBox) {
    let list = gtk::ListBox::new();
    (0..20).for_each(|_| list.append(&row_as_tall_as(50)));
    let rows = scrolled(&list);
    rows.set_max_content_height(200);
    let window = gtk::Window::builder().child(&rows).build();
    window.present();
    wait_for_layout(&list);
    (window, list)
}

/// Hold a drag at the bottom of the rows that show until they scroll, `end`
/// it, and check that they then stay where they are.
fn scrolls_until(end: impl Fn(&gtk::DropTarget)) {
    let (window, list) = shown_scrolling_list();
    let target = target(&list, |_, _| {});
    let scroll = list.adjustment().unwrap();
    let args: [&dyn ToValue; 2] = [&0f64, &199f64];
    target.emit_by_name::<gdk::DragAction>("motion", &args);
    let lit = |index| {
        let row = list.row_at_index(index).unwrap();
        row.state_flags().contains(gtk::StateFlags::DROP_ACTIVE)
    };
    assert!(lit(3));
    wait_until("the row that comes under it is lit", || lit(5));
    end(&target);
    let (stopped_at, frames) = (scroll.value(), Rc::new(Cell::new(0)));
    let counted = frames.clone();
    list.add_tick_callback(move |_, _| {
        counted.set(counted.get() + 1);
        glib::ControlFlow::Continue
    });
    wait_until("frames pass", || frames.get() > 5);
    assert_eq!(scroll.value(), stopped_at);
    window.destroy();
}

#[gtk::test]
fn scrolls_under_a_drag_held_at_the_edge_until_it_leaves_or_drops() {
    scrolls_until(|target| target.emit_by_name::<()>("leave", &[]));
    scrolls_until(|target| {
        let args: [&dyn ToValue; 3] = [&glib::BoxedValue(0u32.to_value()), &0.0, &1.0];
        target.emit_by_name::<bool>("drop", &args);
    });
}
