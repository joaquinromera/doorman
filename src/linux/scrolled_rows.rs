//! The rows scroll under a search field and a link that always show, and the
//! highlighted one is kept in view.

use gtk::prelude::*;
use std::{cell::Cell, rc::Rc};

/// `list` as tall as its rows, scrolling once `height_limit` makes it shorter.
pub fn scrolled(list: &gtk::ListBox) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(list)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .propagate_natural_width(true)
        // The scrollbar shows whenever there are more rows than are in view.
        // An overlay one only comes up under the pointer, and at rest ten
        // rows of many looked like all there are.
        .overlay_scrolling(false)
        // Tab goes from the search field to the rows, with no stop between.
        .focusable(false)
        .build()
}

/// Scroll as little as shows all of `row`, the highlighted one, without
/// giving it the focus. A row just added has no place in the list yet, so
/// that waits for its layout.
pub fn bring_into_view(list: &gtk::ListBox, row: &gtk::ListBoxRow) {
    if row.height() > 0 {
        scroll_to(list, row);
    } else {
        scroll_once_laid_out(list, row);
    }
}

fn scroll_to(list: &gtk::ListBox, row: &gtk::ListBoxRow) {
    let place = list.adjustment().zip(row.compute_bounds(list));
    place.iter().for_each(|(adjustment, bounds)| {
        let top = f64::from(bounds.y());
        adjustment.clamp_page(top, top + f64::from(bounds.height()));
    });
}

/// Scroll to `row` right after the next layout, which places it, and before
/// that frame is drawn, unless another row is highlighted by then.
fn scroll_once_laid_out(list: &gtk::ListBox, row: &gtk::ListBoxRow) {
    // A list not on screen yet comes up at its first row.
    let Some(clock) = list.frame_clock() else {
        return;
    };
    let (list, row) = (list.downgrade(), row.downgrade());
    let listening = Rc::new(Cell::new(None));
    let this = listening.clone();
    let id = clock.connect_layout(move |clock| {
        this.take().into_iter().for_each(|id| clock.disconnect(id));
        let row = row.upgrade().filter(|row| row.is_selected());
        if let Some((list, row)) = list.upgrade().zip(row) {
            scroll_to(&list, &row);
        }
    });
    listening.set(Some(id));
}

#[cfg(test)]
mod tests;
