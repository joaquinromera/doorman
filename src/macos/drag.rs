//! Dragging a row by its handle to put it elsewhere.

use super::{lifted::Lifted, row, rows::Rows};
use objc2::{
    MainThreadMarker, MainThreadOnly,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject, Sel},
};
use objc2_app_kit::{
    NSBox, NSGestureRecognizerDelegate, NSGestureRecognizerState, NSPanGestureRecognizer, NSView,
};
use objc2_foundation::NSPoint;
use std::cell::RefCell;

/// Send `action` to `target` as drags over `view` go, once `delegate` lets
/// one begin.
///
/// # Safety
/// `target` must answer `action`, taking the pan recognizer.
pub unsafe fn listen(
    view: &NSView,
    (target, action): (&AnyObject, Sel),
    delegate: &ProtocolObject<dyn NSGestureRecognizerDelegate>,
    mtm: MainThreadMarker,
) {
    let pan = NSPanGestureRecognizer::alloc(mtm);
    let pan =
        unsafe { NSPanGestureRecognizer::initWithTarget_action(pan, Some(target), Some(action)) };
    pan.setDelegate(Some(delegate));
    view.addGestureRecognizer(&pan);
}

/// The choice whose handle `pan` began on, and where it began, if it did.
/// A pan anywhere else must not begin: it would take the rows' clicks.
pub fn grabbed(pan: &NSPanGestureRecognizer, rows: &Rows) -> Option<(usize, NSPoint)> {
    let view = pan.view()?;
    let (point, moved) = (
        pan.locationInView(Some(&view)),
        pan.translationInView(Some(&view)),
    );
    // Where the drag began, not where it was first noticed.
    let start = NSPoint::new(point.x - moved.x, point.y - moved.y);
    let (row, choice) = rows.row_under(start.y)?;
    row::is_on_handle(&row, start, &view).then_some((choice, start))
}

/// What dragging rows asks of the picker they are in.
pub trait Reorder {
    /// Another row like that of `choice`, to carry under the pointer.
    fn copy_row(&self, choice: usize) -> Retained<NSBox>;
    /// Put the choice at `from` where the one at `to` is.
    fn move_row(&self, from: usize, to: usize);
    fn keep_order(&self);
}

/// The row being dragged, if any.
#[derive(Default)]
pub struct Drag(RefCell<Option<Held>>);

struct Held {
    /// Where the dragged choice was when picked up, and where it is now.
    from: usize,
    choice: usize,
    lifted: Lifted,
}

impl Drag {
    /// Follow `pan` over `rows`.
    pub fn follow(&self, pan: &NSPanGestureRecognizer, rows: &Rows, picker: &impl Reorder) {
        let Some(view) = pan.view() else { return };
        let y = pan.locationInView(Some(&view)).y;
        match pan.state() {
            NSGestureRecognizerState::Began => {
                if let Some((choice, start)) = grabbed(pan, rows) {
                    self.pick_up(choice, (view, start.y), rows, picker);
                }
                self.carry(y, rows, picker);
            }
            NSGestureRecognizerState::Changed => self.carry(y, rows, picker),
            _ => self.put_down(rows, picker),
        }
    }

    /// Lift the row of `choice` over `stack`, held at height `y`.
    fn pick_up(
        &self,
        choice: usize,
        (stack, y): (Retained<NSView>, f64),
        rows: &Rows,
        picker: &impl Reorder,
    ) {
        let Some(frame) = rows.frame_of(choice) else {
            return;
        };
        let lifted = Lifted::new(picker.copy_row(choice), stack, frame, y);
        rows.leave_gap(Some(choice));
        let from = choice;
        *self.0.borrow_mut() = Some(Held {
            from,
            choice,
            lifted,
        });
    }

    fn carry(&self, y: f64, rows: &Rows, picker: &impl Reorder) {
        let mut held = self.0.borrow_mut();
        let Some(held) = held.as_mut() else {
            return;
        };
        // A fast drag is past the last row before it was seen on it.
        if let Some(to) = rows.choice_nearest(y).filter(|&to| to != held.choice) {
            picker.move_row(held.choice, to);
            held.choice = to;
            rows.leave_gap(Some(to));
            held.lifted.raise();
        }
        held.lifted.follow(y);
    }

    /// Let go of the row held, if any, keeping the order if it moved.
    pub fn put_down(&self, rows: &Rows, picker: &impl Reorder) {
        let Some(held) = self.0.take() else {
            return;
        };
        rows.leave_gap(None);
        // It may have been put where only a strip of a row shows.
        rows.show_highlighted(held.choice);
        // Moves only shift the dragged row, so back in place means no change.
        if held.choice != held.from {
            picker.keep_order();
        }
    }
}
