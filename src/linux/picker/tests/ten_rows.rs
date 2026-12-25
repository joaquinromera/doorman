//! A picker with more than ten rows, on a screen with room for ten.

use super::*;
use crate::linux::testing::wait_until;
use std::io;

/// Lower rows while it lives: the tests' screen has no room for ten as tall
/// as the picker's own.
struct LowRows(gtk::CssProvider);

impl LowRows {
    fn new() -> Self {
        let style = gtk::CssProvider::new();
        style.load_from_string(".choice { min-height: 0; } .choice label { font-size: 8px; }");
        let display = gdk::Display::default().unwrap();
        let priority = gtk::STYLE_PROVIDER_PRIORITY_USER;
        gtk::style_context_add_provider_for_display(&display, &style, priority);
        Self(style)
    }
}

impl Drop for LowRows {
    fn drop(&mut self) {
        let display = gdk::Display::default().unwrap();
        gtk::style_context_remove_provider_for_display(&display, &self.0);
    }
}

/// Wait until the first `count` rows show whole and nothing of the next.
fn wait_for_rows_shown(picker: &Picker, count: i32) {
    let list = picker.rows.widget();
    let scroll = list.adjustment().expect("the rows scroll");
    wait_until(&format!("{count} rows show"), || {
        let last = list.row_at_index(count - 1);
        let bounds = last.and_then(|row| row.compute_bounds(list));
        let bottom = bounds.map(|bounds| bounds.y() + bounds.height());
        bottom.is_some_and(|y| y > 0.0 && f64::from(y) == scroll.page_size())
    });
}

/// A picker with rows P1 to P30, laid out.
fn shown_with_thirty() -> Rc<Picker> {
    let choices = (1..=30).map(|n| choice(&format!("P{n}"), None));
    let picker = show_alone(choices.collect(), || {});
    wait_for_layout(picker.rows.widget());
    picker
}

#[gtk::test]
fn a_search_is_limited_by_the_rows_it_leaves() {
    let _low = LowRows::new();
    let picker = shown_with_thirty();
    // P2 gets a third line, so ten rows are taller with it than without.
    picker.show_failure(1, &io::Error::other("gone"));
    wait_for_rows_shown(&picker, 10);
    // P1, P10 to P19 and P21: more than ten, all of one height.
    picker.search.set_text("1");
    wait_for_rows_shown(&picker, 10);
    // P7, P17 and P27.
    picker.search.set_text("7");
    wait_for_rows_shown(&picker, 3);
    picker.search.set_text("");
    wait_for_rows_shown(&picker, 10);
    picker.window.close();
}

#[gtk::test]
fn grows_by_the_line_of_a_row_that_fails_among_the_first_ten() {
    let _low = LowRows::new();
    let picker = shown_with_thirty();
    wait_for_rows_shown(&picker, 10);
    let height = picker.window.height();
    picker.show_failure(9, &io::Error::other("gone"));
    wait_until("the picker grows", || picker.window.height() > height);
    wait_for_rows_shown(&picker, 10);
    picker.window.close();
}
