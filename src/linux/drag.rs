//! Dragging a row by its handle and dropping it on another.

use super::{edge_scroll::EdgeScroll, finger_drag};
use gtk::{gdk, glib, prelude::*};
use std::rc::Rc;

/// Call `drop` with what `carry` gives for the position of the row dragged,
/// asked as the drag starts, and the position of the row it was dropped on.
/// Asked then, since the rows on screen can change during the drag.
pub fn on_row_dropped(
    list: &gtk::ListBox,
    carry: impl Fn(usize) -> Option<usize> + 'static,
    drop: impl Fn(usize, usize) + 'static,
) {
    list.add_controller(source(list, carry));
    list.add_controller(target(list, drop));
    finger_drag::hold_rows_under_handles(list);
}

fn source(
    list: &gtk::ListBox,
    carry: impl Fn(usize) -> Option<usize> + 'static,
) -> gtk::DragSource {
    let source = gtk::DragSource::new();
    source.set_actions(gdk::DragAction::MOVE);
    let list = list.downgrade();
    source.connect_prepare(move |source, x, y| {
        let list = list.upgrade()?;
        let carried = u32::try_from(carry(grabbed(&list, x, y)?)?).ok()?;
        let (picture, (held_x, held_y)) = row_picture(&list, x, y)?;
        source.set_icon(Some(&picture), held_x, held_y);
        Some(gdk::ContentProvider::for_value(&carried.to_value()))
    });
    source
}

/// A picture of the row at `x`, `y`, to carry under the pointer, and where
/// in the row the pointer holds it.
fn row_picture(list: &gtk::ListBox, x: f64, y: f64) -> Option<(gtk::WidgetPaintable, (i32, i32))> {
    let row = list.row_at_y(y as i32)?;
    let bounds = row.compute_bounds(list)?;
    let picture = gtk::WidgetPaintable::new(Some(&row));
    let held = (x as i32 - bounds.x() as i32, y as i32 - bounds.y() as i32);
    Some((picture, held))
}

/// The position of the row whose handle is at `x`, `y`.
pub fn grabbed(list: &gtk::ListBox, x: f64, y: f64) -> Option<usize> {
    let picked = list.pick(x, y, gtk::PickFlags::DEFAULT);
    let on_handle = picked.is_some_and(|widget| widget.has_css_class("handle"));
    let row = list.row_at_y(y as i32).filter(|_| on_handle)?;
    usize::try_from(row.index()).ok()
}

fn target(list: &gtk::ListBox, drop: impl Fn(usize, usize) + 'static) -> gtk::DropTarget {
    let target = gtk::DropTarget::new(glib::Type::U32, gdk::DragAction::MOVE);
    let edge = Rc::new(EdgeScroll::default());
    show_where_it_lands(&target, list, &edge);
    let list = list.downgrade();
    target.connect_drop(move |_, value, _, y| {
        edge.over();
        let from = value.get::<u32>().ok();
        let onto = list.upgrade().and_then(|list| {
            list.drag_unhighlight_row();
            list.row_at_y(y as i32)
        });
        let Some((from, onto)) = from.zip(onto) else {
            return false;
        };
        drop(from as usize, onto.index() as usize);
        true
    });
    target
}

/// Highlight the row a drag is over, and bring those out of view under it
/// while it is held at an edge.
fn show_where_it_lands(target: &gtk::DropTarget, list: &gtk::ListBox, edge: &Rc<EdgeScroll>) {
    let (over, held) = (list.downgrade(), edge.clone());
    target.connect_motion(move |_, _, y| {
        over.upgrade().iter().for_each(|list| {
            highlight_row_at(list, y);
            let scrolled = list.downgrade();
            held.hold(list, y, move |y| {
                scrolled
                    .upgrade()
                    .iter()
                    .for_each(|l| highlight_row_at(l, y));
            });
        });
        gdk::DragAction::MOVE
    });
    let (left, edge) = (list.downgrade(), edge.clone());
    target.connect_leave(move |_| {
        edge.over();
        left.upgrade().iter().for_each(|l| l.drag_unhighlight_row());
    });
}

fn highlight_row_at(list: &gtk::ListBox, y: f64) {
    match list.row_at_y(y as i32) {
        Some(row) => list.drag_highlight_row(&row),
        None => list.drag_unhighlight_row(),
    }
}

#[cfg(test)]
mod tests;
