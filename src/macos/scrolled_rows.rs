//! The part of the picker that scrolls: at most ten rows show at a time, or
//! as many as the screen has room for.

use objc2::{MainThreadMarker, rc::Retained};
use objc2_app_kit::{
    NSControlSize, NSLayoutConstraint, NSScrollElasticity, NSScrollView, NSStackView,
};
use objc2_foundation::NSPoint;

/// How many rows show at once: as many as have a digit to open them.
const MOST_ROWS: usize = 10;

pub struct ScrolledRows {
    scroll: Retained<NSScrollView>,
    stack: Retained<NSStackView>,
    /// Holds the scroll view to the height of the rows that show.
    height: Retained<NSLayoutConstraint>,
}

impl ScrolledRows {
    /// Scrolls the rows in `stack` in a view `width` wide.
    pub fn new(stack: Retained<NSStackView>, width: f64, mtm: MainThreadMarker) -> Self {
        let scroll = clear_scroll_view(mtm);
        scroll.setDocumentView(Some(&stack));
        hold_in_place(&stack, &scroll);
        scroll
            .widthAnchor()
            .constraintEqualToConstant(width)
            .setActive(true);
        let height = scroll.heightAnchor().constraintEqualToConstant(0.0);
        height.setActive(true);
        Self {
            scroll,
            stack,
            height,
        }
    }

    pub fn view(&self) -> &NSScrollView {
        &self.scroll
    }

    /// How tall the part that shows is.
    pub fn height(&self) -> f64 {
        self.height.constant()
    }

    /// Show ten of the rows now in the stack, fewer if there are fewer or if
    /// ten are taller than `room`.
    pub fn fit(&self, room: f64) {
        self.scroll.layoutSubtreeIfNeeded();
        let bottoms = self.bottoms();
        let height = height_of_whole_rows(&bottoms, room);
        self.height.setConstant(height);
        // Rows that all show stay put under two fingers.
        let more = bottoms.last().is_some_and(|&last| last > height);
        self.scroll.setVerticalScrollElasticity(if more {
            NSScrollElasticity::Automatic
        } else {
            NSScrollElasticity::None
        });
    }

    pub fn scroll_to_top(&self) {
        // The stack measures from its bottom up.
        let top = NSPoint::new(0.0, self.stack.bounds().size.height);
        self.stack.scrollPoint(top);
    }

    /// Show the scroller for a moment, if there is more to scroll to.
    pub fn flash_scroller(&self) {
        self.scroll.flashScrollers();
    }

    /// How far down the stack each row ends, from the first row on. Measured,
    /// since rows can differ in height.
    fn bottoms(&self) -> Vec<f64> {
        let stack_height = self.stack.bounds().size.height;
        let rows = self.stack.arrangedSubviews();
        rows.iter()
            .map(|row| stack_height - row.frame().origin.y)
            .collect()
    }
}

/// How tall the first rows are, up to ten of them, that fit whole in `room`,
/// given where each one ends. The first counts even without room for it.
fn height_of_whole_rows(bottoms: &[f64], room: f64) -> f64 {
    let first_ten = bottoms.iter().copied().take(MOST_ROWS);
    let whole = first_ten.take_while(|&bottom| bottom <= room).last();
    whole.or(bottoms.first().copied()).unwrap_or(0.0)
}

/// A scroll view that shows nothing of its own but a thin scroller, where the
/// person's settings ask for one.
fn clear_scroll_view(mtm: MainThreadMarker) -> Retained<NSScrollView> {
    let scroll = NSScrollView::new(mtm);
    scroll.setDrawsBackground(false);
    scroll.setHorizontalScrollElasticity(NSScrollElasticity::None);
    scroll.setAutohidesScrollers(true);
    scroll.setHasVerticalScroller(true);
    if let Some(scroller) = scroll.verticalScroller() {
        scroller.setControlSize(NSControlSize::Small);
    }
    scroll
}

/// Give `stack` the height of its rows, whatever part of it shows.
fn hold_in_place(stack: &NSStackView, scroll: &NSScrollView) {
    let clip = scroll.contentView();
    stack.setTranslatesAutoresizingMaskIntoConstraints(false);
    let left = stack
        .leadingAnchor()
        .constraintEqualToAnchor(&clip.leadingAnchor());
    let bottom = stack
        .bottomAnchor()
        .constraintEqualToAnchor(&clip.bottomAnchor());
    left.setActive(true);
    bottom.setActive(true);
}

#[cfg(test)]
mod tests {
    use super::height_of_whole_rows;

    /// Where `count` rows of 56 points, 2 apart, end.
    fn alike(count: usize) -> Vec<f64> {
        (0..count).map(|row| 56.0 + 58.0 * row as f64).collect()
    }

    #[test]
    fn up_to_ten_rows_show_whole() {
        assert_eq!(height_of_whole_rows(&alike(1), 1000.0), 56.0);
        assert_eq!(height_of_whole_rows(&alike(9), 1000.0), 520.0);
        assert_eq!(height_of_whole_rows(&alike(10), 1000.0), 578.0);
    }

    #[test]
    fn of_more_rows_ten_show() {
        assert_eq!(height_of_whole_rows(&alike(11), 1000.0), 578.0);
        assert_eq!(height_of_whole_rows(&alike(44), 1000.0), 578.0);
    }

    #[test]
    fn a_low_screen_shows_the_rows_that_fit_whole() {
        assert_eq!(height_of_whole_rows(&alike(44), 578.0), 578.0);
        assert_eq!(height_of_whole_rows(&alike(44), 577.0), 520.0);
        assert_eq!(height_of_whole_rows(&alike(10), 300.0), 288.0);
    }

    #[test]
    fn one_row_shows_even_without_room() {
        assert_eq!(height_of_whole_rows(&alike(44), 20.0), 56.0);
        assert_eq!(height_of_whole_rows(&alike(44), -20.0), 56.0);
    }

    #[test]
    fn no_rows_take_no_height() {
        assert_eq!(height_of_whole_rows(&[], 1000.0), 0.0);
    }

    #[test]
    fn a_taller_row_counts_when_among_the_first_ten() {
        let mut bottoms = alike(12);
        bottoms[2..].iter_mut().for_each(|bottom| *bottom += 20.0);
        assert_eq!(height_of_whole_rows(&bottoms, 1000.0), 598.0);
        let mut bottoms = alike(12);
        bottoms[10..].iter_mut().for_each(|bottom| *bottom += 20.0);
        assert_eq!(height_of_whole_rows(&bottoms, 1000.0), 578.0);
    }
}
