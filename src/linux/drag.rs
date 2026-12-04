//! Dragging a row by its handle and dropping it on another.

use gtk::{gdk, glib, prelude::*};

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
        carry_picture_of(source, &list, x, y);
        Some(gdk::ContentProvider::for_value(&carried.to_value()))
    });
    source
}

/// Show a picture of the row at `x`, `y` under the pointer, held there.
fn carry_picture_of(source: &gtk::DragSource, list: &gtk::ListBox, x: f64, y: f64) -> Option<()> {
    let row = list.row_at_y(y as i32)?;
    let bounds = row.compute_bounds(list)?;
    let picture = gtk::WidgetPaintable::new(Some(&row));
    let held = (x as i32 - bounds.x() as i32, y as i32 - bounds.y() as i32);
    source.set_icon(Some(&picture), held.0, held.1);
    Some(())
}

/// The position of the row whose handle is at `x`, `y`.
fn grabbed(list: &gtk::ListBox, x: f64, y: f64) -> Option<usize> {
    let picked = list.pick(x, y, gtk::PickFlags::DEFAULT);
    let on_handle = picked.is_some_and(|widget| widget.has_css_class("handle"));
    let row = list.row_at_y(y as i32).filter(|_| on_handle)?;
    usize::try_from(row.index()).ok()
}

fn target(list: &gtk::ListBox, drop: impl Fn(usize, usize) + 'static) -> gtk::DropTarget {
    let target = gtk::DropTarget::new(glib::Type::U32, gdk::DragAction::MOVE);
    show_where_it_lands(&target, list);
    let list = list.downgrade();
    target.connect_drop(move |_, value, _, y| {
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

/// Highlight the row a drag is over.
fn show_where_it_lands(target: &gtk::DropTarget, list: &gtk::ListBox) {
    let over = list.downgrade();
    target.connect_motion(move |_, _, y| {
        over.upgrade().iter().for_each(|l| highlight_row_at(l, y));
        gdk::DragAction::MOVE
    });
    let left = list.downgrade();
    target.connect_leave(move |_| {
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
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    /// Two rows on screen, laid out, each a title then a handle.
    fn shown_list() -> (gtk::Window, gtk::ListBox) {
        let list = gtk::ListBox::new();
        for title in ["Home", "Work"] {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            row.append(&gtk::Label::new(Some(title)));
            let handle = gtk::Image::from_icon_name("list-drag-handle-symbolic");
            handle.add_css_class("handle");
            row.append(&handle);
            list.append(&row);
        }
        let window = gtk::Window::builder().child(&list).build();
        window.present();
        while list.width() == 0 {
            glib::MainContext::default().iteration(true);
        }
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
}
