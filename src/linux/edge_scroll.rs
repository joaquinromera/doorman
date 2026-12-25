//! Scrolls a list while a dragged row is held near its top or bottom edge, so
//! that it can be dropped on a row that did not show.

use gtk::{glib, prelude::*};
use std::{cell::Cell, rc::Rc};

/// How near the edge, in pixels: less than a row, so that the first and last
/// of those that show can still be dropped on.
const NEAR: f64 = 36.0;

/// At the very edge, in pixels a second: some ten rows.
const FASTEST: f64 = 600.0;

/// Where a drag is over a list that scrolls.
#[derive(Default)]
pub struct EdgeScroll {
    /// How far below the top of the rows that show, while over them.
    held_at: Cell<Option<f64>>,
}

impl EdgeScroll {
    /// The drag is at height `y` in `list`. From now until it is over, `moved`
    /// hears its height in the list each time the rows scroll under it.
    pub fn hold(self: &Rc<Self>, list: &gtk::ListBox, y: f64, moved: impl Fn(f64) + 'static) {
        let Some(scroll) = list.adjustment() else {
            return;
        };
        let held_before = self.held_at.replace(Some(y - scroll.value()));
        if held_before.is_none() {
            self.scroll_until_over(list, scroll, moved);
        }
    }

    /// The drag left the list, or dropped its row.
    pub fn over(&self) {
        self.held_at.set(None);
    }

    fn scroll_until_over(
        self: &Rc<Self>,
        list: &gtk::ListBox,
        scroll: gtk::Adjustment,
        moved: impl Fn(f64) + 'static,
    ) {
        let (this, last) = (self.clone(), Cell::new(None));
        list.add_tick_callback(move |_, clock| {
            let Some(held_at) = this.held_at.get() else {
                return glib::ControlFlow::Break;
            };
            let now = clock.frame_time();
            let since = now - last.replace(Some(now)).unwrap_or(now);
            let before = scroll.value();
            scroll.set_value(before + speed(held_at, scroll.page_size()) * since as f64 / 1e6);
            if scroll.value() != before {
                moved(scroll.value() + held_at);
            }
            glib::ControlFlow::Continue
        });
    }
}

/// How fast to scroll, in pixels a second and up when negative, with a drag
/// `held_at` below the top of the `shown` pixels of the list.
fn speed(held_at: f64, shown: f64) -> f64 {
    let into = |distance: f64| (1.0 - distance.max(0.0) / NEAR).max(0.0);
    FASTEST * (into(shown - held_at) - into(held_at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linux::{
        scrolled_rows,
        testing::{row_as_tall_as, wait_for_layout, wait_until},
    };

    #[test]
    fn scrolls_faster_the_nearer_the_edge() {
        let speeds = [0.0, 18.0, 36.0, 250.0, 464.0, 482.0, 500.0].map(|at| speed(at, 500.0));
        assert_eq!(speeds, [-600.0, -300.0, 0.0, 0.0, 0.0, 300.0, 600.0]);
        assert_eq!([speed(-5.0, 500.0), speed(505.0, 500.0)], [-600.0, 600.0]);
    }

    /// Twenty rows of 50 pixels on screen, in room for four.
    fn shown() -> (gtk::Window, gtk::ListBox, gtk::Adjustment) {
        let list = gtk::ListBox::new();
        (0..20).for_each(|_| list.append(&row_as_tall_as(50)));
        let rows = scrolled_rows::scrolled(&list);
        rows.set_max_content_height(200);
        let window = gtk::Window::builder().child(&rows).build();
        window.present();
        wait_for_layout(&list);
        let scroll = list.adjustment().unwrap();
        (window, list, scroll)
    }

    #[gtk::test]
    fn scrolls_down_and_back_up_under_a_drag_held_at_the_edge() {
        let (window, list, scroll) = shown();
        let (edge, at) = (Rc::new(EdgeScroll::default()), Rc::new(Cell::new(0.0)));
        let seen = at.clone();
        edge.hold(&list, 199.0, move |y| seen.set(y));
        wait_until("the rows scroll down", || scroll.value() > 60.0);
        assert_eq!(at.get(), scroll.value() + 199.0);
        edge.hold(&list, scroll.value() + 1.0, |_| ());
        wait_until("the rows scroll back", || scroll.value() == 0.0);
        assert_eq!(at.get(), 1.0, "still told as it began");
        edge.over();
        window.destroy();
    }

    #[gtk::test]
    fn holds_still_away_from_the_edges_and_once_the_drag_is_over() {
        let (window, list, scroll) = shown();
        let edge = Rc::new(EdgeScroll::default());
        let frames = Rc::new(Cell::new(0));
        let counted = frames.clone();
        list.add_tick_callback(move |_, _| {
            counted.set(counted.get() + 1);
            glib::ControlFlow::Continue
        });
        let wait_for_frames = |count| {
            let from = frames.get();
            wait_until("frames pass", || frames.get() >= from + count);
        };
        edge.hold(&list, 100.0, |_| panic!("nothing scrolled"));
        wait_for_frames(5);
        assert_eq!(scroll.value(), 0.0);
        edge.over();
        wait_for_frames(2);
        edge.hold(&list, 199.0, |_| ());
        edge.over();
        wait_for_frames(5);
        assert_eq!(scroll.value(), 0.0);
        window.destroy();
    }
}
