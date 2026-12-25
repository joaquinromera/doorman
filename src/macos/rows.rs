//! The rows on screen: which choice each one opens, and which one is
//! highlighted for Return.

use super::row;
use objc2::rc::Retained;
use objc2_app_kit::{NSBox, NSStackView, NSView};
use objc2_foundation::NSRect;
use std::{
    cell::{Cell, RefCell},
    ops::Range,
};

pub struct Rows {
    stack: Retained<NSStackView>,
    /// Top to bottom, each row with the index of the choice it opens.
    shown: RefCell<Vec<(Retained<NSBox>, usize)>>,
    highlighted: Cell<usize>,
}

impl Rows {
    pub fn new(stack: Retained<NSStackView>) -> Self {
        Self {
            stack,
            shown: RefCell::default(),
            highlighted: Cell::new(0),
        }
    }

    /// Put `rows` on screen in place of the current ones, the first one
    /// highlighted.
    pub fn replace(&self, rows: Vec<(Retained<NSBox>, usize)>) {
        self.shown
            .borrow()
            .iter()
            .for_each(|(old, _)| old.removeFromSuperview());
        rows.iter()
            .for_each(|(row, _)| self.stack.addArrangedSubview(row));
        *self.shown.borrow_mut() = rows;
        self.highlight(0);
    }

    /// The positions of the rows that open the choices from `first` to `last`.
    /// The rows are in the order of their choices.
    pub fn positions_of(&self, first: usize, last: usize) -> Range<usize> {
        let shown = self.shown.borrow();
        let start = shown.partition_point(|(_, choice)| *choice < first);
        start..shown.partition_point(|(_, choice)| *choice <= last)
    }

    /// Put `row`, which opens `choice`, on screen in place of the one at
    /// `position`.
    pub fn replace_at(&self, position: usize, row: Retained<NSBox>, choice: usize) {
        self.stack
            .insertArrangedSubview_atIndex(&row, position as isize);
        row::set_highlighted(&row, position == self.highlighted.get());
        let shown = &mut self.shown.borrow_mut()[position];
        let (old, _) = std::mem::replace(shown, (row, choice));
        old.removeFromSuperview();
    }

    /// Move the highlight one row down or up, staying within the rows, and
    /// scroll no further than it takes to show it.
    pub fn move_highlight(&self, down: bool) {
        let current = self.highlighted.get();
        self.highlight(if down {
            current + 1
        } else {
            current.saturating_sub(1)
        });
        self.scroll_to_highlighted();
    }

    pub fn highlighted_choice(&self) -> Option<usize> {
        self.choice_at(self.highlighted.get())
    }

    /// The choice the row at `position`, counting from 0, opens.
    pub fn choice_at(&self, position: usize) -> Option<usize> {
        self.shown.borrow().get(position).map(|(_, choice)| *choice)
    }

    /// The choice `view` opens, if it is one of the rows.
    pub fn choice_of(&self, view: &NSView) -> Option<usize> {
        let shown = self.shown.borrow();
        let is_view = |row: &NSView| std::ptr::eq(row, view);
        let found = shown.iter().find(|(row, _)| is_view(row));
        found.map(|(_, choice)| *choice)
    }

    /// The choice of the row nearest to height `y` in the stack, of those that
    /// show.
    pub fn choice_nearest(&self, y: f64) -> Option<usize> {
        let y = within(y, &extent(self.stack.visibleRect()));
        let shown = self.shown.borrow();
        let away = |row: &NSBox| (within(y, &extent(row.frame())) - y).abs();
        let nearest = shown
            .iter()
            .min_by(|(one, _), (other, _)| away(one).total_cmp(&away(other)));
        nearest.map(|(_, choice)| *choice)
    }

    /// The row that shows at height `y` in the stack, with the choice it opens.
    /// None where the rows are scrolled out of view.
    pub fn row_under(&self, y: f64) -> Option<(Retained<NSBox>, usize)> {
        let covers = |rect: NSRect| extent(rect).contains(&y);
        if !covers(self.stack.visibleRect()) {
            return None;
        }
        let shown = self.shown.borrow();
        let found = shown.iter().find(|(row, _)| covers(row.frame()));
        found.cloned()
    }

    /// Where the row opening `choice` is in the stack.
    pub fn frame_of(&self, choice: usize) -> Option<NSRect> {
        let shown = self.shown.borrow();
        let found = shown.iter().find(|row| row.1 == choice);
        found.map(|(row, _)| row.frame())
    }

    /// Blank out the row opening `choice`, and show all the others.
    pub fn leave_gap(&self, choice: Option<usize>) {
        for (row, opens) in self.shown.borrow().iter() {
            row.setAlphaValue(if Some(*opens) == choice { 0.0 } else { 1.0 });
        }
    }

    /// Highlight the row opening `choice` and bring it whole into view, if it
    /// is one of the rows.
    pub fn show_highlighted(&self, choice: usize) {
        let found = self.shown.borrow().iter().position(|row| row.1 == choice);
        if let Some(position) = found {
            self.highlight(position);
            self.scroll_to_highlighted();
        }
    }

    /// Scroll no further than it takes to show the highlighted row whole.
    fn scroll_to_highlighted(&self) {
        if let Some((row, _)) = self.shown.borrow().get(self.highlighted.get()) {
            row.scrollRectToVisible(row.bounds());
        }
    }

    fn highlight(&self, position: usize) {
        let shown = self.shown.borrow();
        let position = position.min(shown.len().saturating_sub(1));
        shown
            .iter()
            .enumerate()
            .for_each(|(i, (row, _))| row::set_highlighted(row, i == position));
        self.highlighted.set(position);
    }
}

/// Where `rect` begins and ends, from the bottom up.
fn extent(rect: NSRect) -> Range<f64> {
    rect.origin.y..rect.origin.y + rect.size.height
}

/// `y`, or the height just inside `extent` that is nearest to it.
fn within(y: f64, extent: &Range<f64>) -> f64 {
    const INSIDE: f64 = 1.0;
    y.min(extent.end - INSIDE).max(extent.start)
}

#[cfg(test)]
mod tests {
    use super::within;

    #[test]
    fn a_height_beyond_the_edges_comes_back_just_inside() {
        let showing = 100.0..678.0;
        assert_eq!(within(300.0, &showing), 300.0);
        assert_eq!(within(20.0, &showing), 100.0);
        assert!(showing.contains(&within(900.0, &showing)));
        assert!(showing.contains(&within(678.0, &showing)));
    }
}
