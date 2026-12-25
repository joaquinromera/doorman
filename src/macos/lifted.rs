//! The row carried under the pointer while its place in the list is a gap.

use objc2::rc::Retained;
use objc2_app_kit::{NSBox, NSColor, NSView, NSWindowOrderingMode};
use objc2_foundation::{NSPoint, NSRect};
use std::ops::Range;

pub struct Lifted {
    row: Retained<NSBox>,
    stack: Retained<NSView>,
    /// How far above the row's origin it was taken hold of.
    grab: f64,
}

impl Lifted {
    /// Show `row` over `stack` at `frame`, held at height `y`.
    pub fn new(row: Retained<NSBox>, stack: Retained<NSView>, frame: NSRect, y: f64) -> Self {
        // Solid and outlined, to stand out from the rows it passes over.
        row.setFillColor(&NSColor::windowBackgroundColor());
        row.setBorderWidth(1.0);
        row.setBorderColor(&NSColor::separatorColor());
        row.setFrame(frame);
        let grab = y - frame.origin.y;
        let lifted = Self { row, stack, grab };
        lifted.raise();
        lifted
    }

    /// Keep above rows added since.
    pub fn raise(&self) {
        let above = NSWindowOrderingMode::Above;
        self.stack
            .addSubview_positioned_relativeTo(&self.row, above, None);
    }

    /// Follow the pointer to height `y`, staying in the part of the rows that
    /// shows.
    pub fn follow(&self, y: f64) {
        let frame = self.row.frame();
        let bottom = kept_in_view(
            y - self.grab,
            extent(frame),
            extent(self.stack.visibleRect()),
        );
        self.row
            .setFrameOrigin(NSPoint::new(frame.origin.x, bottom));
    }
}

/// Where `rect` begins and ends, from the bottom up.
fn extent(rect: NSRect) -> Range<f64> {
    rect.origin.y..rect.origin.y + rect.size.height
}

/// Where the bottom of a row now at `row` goes on its way to `wanted`, to stay
/// within `showing`. A row cut by a scroll may stay as cut as it is, so it
/// does not jump when picked up.
fn kept_in_view(wanted: f64, row: Range<f64>, showing: Range<f64>) -> f64 {
    let lowest = showing.start;
    let highest = (showing.end - (row.end - row.start)).max(lowest);
    let in_part = row.end > showing.start && row.start < showing.end;
    if in_part {
        wanted.clamp(lowest.min(row.start), highest.max(row.start))
    } else {
        wanted.clamp(lowest, highest)
    }
}

impl Drop for Lifted {
    fn drop(&mut self) {
        self.row.removeFromSuperview();
    }
}

#[cfg(test)]
mod tests {
    use super::kept_in_view;

    /// What shows of the rows in these tests.
    const SHOWING: std::ops::Range<f64> = 100.0..678.0;

    #[test]
    fn a_row_in_view_goes_where_it_is_wanted_up_to_the_edges() {
        let row = 300.0..356.0;
        assert_eq!(kept_in_view(400.0, row.clone(), SHOWING), 400.0);
        assert_eq!(kept_in_view(20.0, row.clone(), SHOWING), 100.0);
        assert_eq!(kept_in_view(900.0, row, SHOWING), 622.0);
    }

    #[test]
    fn a_cut_row_does_not_jump_when_picked_up() {
        assert_eq!(kept_in_view(60.0, 60.0..116.0, SHOWING), 60.0);
        assert_eq!(kept_in_view(670.0, 670.0..726.0, SHOWING), 670.0);
    }

    #[test]
    fn a_cut_row_is_only_carried_into_view() {
        assert_eq!(kept_in_view(75.0, 60.0..116.0, SHOWING), 75.0);
        assert_eq!(kept_in_view(40.0, 60.0..116.0, SHOWING), 60.0);
        assert_eq!(kept_in_view(650.0, 670.0..726.0, SHOWING), 650.0);
        assert_eq!(kept_in_view(690.0, 670.0..726.0, SHOWING), 670.0);
    }

    #[test]
    fn a_row_scrolled_out_of_view_comes_back_to_the_edge() {
        assert_eq!(kept_in_view(20.0, 0.0..56.0, SHOWING), 100.0);
        assert_eq!(kept_in_view(900.0, 800.0..856.0, SHOWING), 622.0);
    }

    #[test]
    fn a_row_taller_than_what_shows_stays_at_its_bottom() {
        assert_eq!(kept_in_view(110.0, 100.0..156.0, 100.0..130.0), 100.0);
    }
}
