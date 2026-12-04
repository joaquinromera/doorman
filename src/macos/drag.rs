//! Dragging a row by its handle to put it elsewhere.

use super::{row, rows::Rows};
use objc2::{
    MainThreadMarker, MainThreadOnly,
    runtime::{AnyObject, Sel},
};
use objc2_app_kit::{NSGestureRecognizerState, NSPanGestureRecognizer, NSView};
use std::cell::Cell;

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

/// The choice being dragged, if any.
#[derive(Default)]
pub struct Drag(Cell<Option<usize>>);

impl Drag {
    /// Follow `pan` over `rows`, calling `move_row` with the choice dragged
    /// and the one it is now over, then `drop` on release.
    pub fn follow(
        &self,
        pan: &NSPanGestureRecognizer,
        rows: &Rows,
        move_row: impl Fn(usize, usize),
        drop: impl Fn(),
    ) {
        let Some(view) = pan.view() else { return };
        let point = pan.locationInView(Some(&view));
        let under = rows.choice_under(point.y);
        match pan.state() {
            NSGestureRecognizerState::Began => {
                // Where the drag began, not where it was first noticed.
                let start_y = point.y - pan.translationInView(Some(&view)).y;
                let start_x = point.x - pan.translationInView(Some(&view)).x;
                let on_handle = row::is_on_handle(start_x);
                self.0.set(rows.choice_under(start_y).filter(|_| on_handle));
            }
            NSGestureRecognizerState::Changed => {
                if let (Some(from), Some(to)) = (self.0.get(), under)
                    && from != to
                {
                    move_row(from, to);
                    self.0.set(Some(to));
                }
            }
            _ => {
                if self.0.take().is_some() {
                    drop();
                }
            }
        }
    }
}
