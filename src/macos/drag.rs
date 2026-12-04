//! Dragging a row by its handle to put it elsewhere.

use super::{lifted::Lifted, row, rows::Rows};
use objc2::{
    MainThreadMarker, MainThreadOnly,
    rc::Retained,
    runtime::{AnyObject, Sel},
};
use objc2_app_kit::{NSBox, NSGestureRecognizerState, NSPanGestureRecognizer, NSView};
use objc2_foundation::NSPoint;
use std::cell::RefCell;

/// Send `action` to `target` as drags over `view` go.
///
/// # Safety
/// `target` must answer `action`, taking the pan recognizer.
pub unsafe fn listen(view: &NSView, target: &AnyObject, action: Sel, mtm: MainThreadMarker) {
    let pan = NSPanGestureRecognizer::alloc(mtm);
    let pan =
        unsafe { NSPanGestureRecognizer::initWithTarget_action(pan, Some(target), Some(action)) };
    view.addGestureRecognizer(&pan);
}

/// What dragging rows asks of the picker they are in.
pub trait Reorder {
    /// Another row like that of `choice`, to carry under the pointer.
    fn copy_row(&self, choice: usize) -> Retained<NSBox>;
    /// Put the choice at `from` where the one at `to` is.
    fn move_row(&self, from: usize, to: usize);
    fn keep_order(&self);
}

/// The choice being dragged and the row carried for it, if any.
#[derive(Default)]
pub struct Drag(RefCell<Option<(usize, Lifted)>>);

impl Drag {
    /// Follow `pan` over `rows`.
    pub fn follow(&self, pan: &NSPanGestureRecognizer, rows: &Rows, picker: &impl Reorder) {
        let Some(view) = pan.view() else { return };
        let point = pan.locationInView(Some(&view));
        match pan.state() {
            NSGestureRecognizerState::Began => {
                // Where the drag began, not where it was first noticed.
                let moved = pan.translationInView(Some(&view));
                let start = NSPoint::new(point.x - moved.x, point.y - moved.y);
                self.pick_up(view, start, rows, picker);
                self.carry(point.y, rows, picker);
            }
            NSGestureRecognizerState::Changed => self.carry(point.y, rows, picker),
            _ => self.put_down(rows, picker),
        }
    }

    /// Lift the row whose handle is at `start`, if any.
    fn pick_up(&self, stack: Retained<NSView>, start: NSPoint, rows: &Rows, picker: &impl Reorder) {
        let under = rows.choice_under(start.y);
        let Some(choice) = under.filter(|_| row::is_on_handle(start.x)) else {
            return;
        };
        let Some(frame) = rows.frame_of(choice) else {
            return;
        };
        let lifted = Lifted::new(picker.copy_row(choice), stack, frame, start.y);
        rows.leave_gap(Some(choice));
        *self.0.borrow_mut() = Some((choice, lifted));
    }

    fn carry(&self, y: f64, rows: &Rows, picker: &impl Reorder) {
        let mut held = self.0.borrow_mut();
        let Some((choice, lifted)) = held.as_mut() else {
            return;
        };
        if let Some(to) = rows.choice_under(y).filter(|to| to != choice) {
            picker.move_row(*choice, to);
            *choice = to;
            rows.leave_gap(Some(to));
            lifted.raise();
        }
        lifted.follow(y);
    }

    fn put_down(&self, rows: &Rows, picker: &impl Reorder) {
        let Some((choice, _lifted)) = self.0.take() else {
            return;
        };
        rows.leave_gap(None);
        rows.highlight_choice(choice);
        picker.keep_order();
    }
}
