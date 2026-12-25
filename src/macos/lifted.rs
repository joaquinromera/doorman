//! The row carried under the pointer while its place in the list is a gap.

use objc2::rc::Retained;
use objc2_app_kit::{NSBox, NSColor, NSView, NSWindowOrderingMode};
use objc2_foundation::{NSPoint, NSRect};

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

    /// Follow the pointer to height `y`, staying within the rows that show.
    pub fn follow(&self, y: f64) {
        let frame = self.row.frame();
        let showing = self.stack.visibleRect();
        let lowest = showing.origin.y;
        let highest = (lowest + showing.size.height - frame.size.height).max(lowest);
        let origin = NSPoint::new(frame.origin.x, (y - self.grab).clamp(lowest, highest));
        self.row.setFrameOrigin(origin);
    }
}

impl Drop for Lifted {
    fn drop(&mut self) {
        self.row.removeFromSuperview();
    }
}
