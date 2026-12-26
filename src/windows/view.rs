//! Which rows are in view, and which of them is highlighted.

use std::ops::Range;

/// How many rows show at once, as on macOS and Linux.
const MOST_ROWS: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    rows: usize,
    /// How many show at once.
    shown: usize,
    /// The topmost row in view.
    first: usize,
    highlighted: usize,
}

impl View {
    /// The first of `rows` rows, on a screen with room for `fitting`.
    pub fn new(rows: usize, fitting: usize) -> Self {
        let shown = rows.min(fitting.clamp(1, MOST_ROWS));
        let (first, highlighted) = (0, 0);
        Self {
            rows,
            shown,
            first,
            highlighted,
        }
    }

    pub fn shown(&self) -> usize {
        self.shown
    }

    /// The rows in view, from the top.
    pub fn in_view(&self) -> Range<usize> {
        self.first..self.first + self.shown
    }

    /// The row at `position` in view.
    pub fn row_at(&self, position: usize) -> Option<usize> {
        self.in_view().nth(position)
    }

    /// The highlighted row, unless there is none at all.
    pub fn highlighted(&self) -> Option<usize> {
        (self.rows > 0).then_some(self.highlighted)
    }

    pub fn up(self) -> Self {
        self.highlight(self.highlighted.saturating_sub(1))
    }

    pub fn down(self) -> Self {
        self.highlight(self.highlighted + 1)
    }

    /// The same `rows` further down, or up if negative, as far as there are
    /// any. The highlight stays on its row, in view or not.
    pub fn scrolled(self, rows: i32) -> Self {
        let first = self.first.saturating_add_signed(rows as isize);
        Self {
            first: first.min(self.rows - self.shown),
            ..self
        }
    }

    /// Whether there are rows out of view.
    pub fn scrolls(&self) -> bool {
        self.shown < self.rows
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Highlight `row`, or the last one if it is past that, and bring it in
    /// view.
    pub fn highlight(self, row: usize) -> Self {
        let highlighted = row.min(self.rows.saturating_sub(1));
        let lowest_first = highlighted.saturating_sub(self.shown.saturating_sub(1));
        let first = self.first.clamp(lowest_first, highlighted);
        Self {
            first,
            highlighted,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn times(count: usize, view: View, step: fn(View) -> View) -> View {
        (0..count).fold(view, |view, _| step(view))
    }

    #[test]
    fn shows_ten_rows_at_most_and_fewer_on_a_small_screen() {
        assert_eq!(View::new(3, 20).shown(), 3);
        assert_eq!(View::new(12, 20).shown(), 10);
        assert_eq!(View::new(12, 4).shown(), 4);
        assert_eq!(View::new(12, 0).shown(), 1, "one, however small it is");
    }

    #[test]
    fn stops_at_the_first_and_the_last_row() {
        let view = View::new(3, 20);
        assert_eq!(view.highlighted(), Some(0));
        assert_eq!(view.up().highlighted(), Some(0));
        assert_eq!(view.down().highlighted(), Some(1));
        assert_eq!(times(5, view, View::down).highlighted(), Some(2));
        assert_eq!(times(2, view, View::down).up().highlighted(), Some(1));
    }

    #[test]
    fn moves_the_rows_only_to_keep_the_highlighted_one_in_view() {
        let view = View::new(5, 3);
        assert_eq!(view.in_view(), 0..3);
        assert_eq!(
            [0, 2, 3].map(|at| view.row_at(at)),
            [Some(0), Some(2), None]
        );
        assert_eq!(times(2, view, View::down).in_view(), 0..3);
        let last = times(4, view, View::down);
        assert_eq!(last.in_view(), 2..5);
        assert_eq!(last.row_at(2), Some(4));
        assert_eq!(times(2, last, View::up).in_view(), 2..5);
        assert_eq!(times(3, last, View::up).in_view(), 1..4);
    }

    #[test]
    fn scrolls_as_far_as_there_are_rows_and_back_to_the_highlighted_one() {
        let view = View::new(5, 3);
        assert_eq!(view.scrolled(1).in_view(), 1..4);
        assert_eq!(view.scrolled(9).in_view(), 2..5);
        assert_eq!(view.scrolled(9).scrolled(-1).in_view(), 1..4);
        assert_eq!(view.scrolled(-1).in_view(), 0..3);
        let away = view.scrolled(2);
        assert_eq!(away.highlighted(), Some(0));
        assert_eq!(away.down().in_view(), 1..4);
        assert_eq!(View::new(2, 3).scrolled(1).in_view(), 0..2);
        assert!(view.scrolls() && !View::new(3, 3).scrolls());
    }

    #[test]
    fn highlights_nothing_without_rows() {
        let view = View::new(0, 20);
        assert_eq!(view.highlighted(), None);
        assert_eq!(view.down().highlighted(), None);
        assert!(view.down().in_view().is_empty());
    }
}
