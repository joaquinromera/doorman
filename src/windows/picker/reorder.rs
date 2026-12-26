//! Dragging a row by its handle to put it elsewhere. The row moves along
//! under the pointer, and the order is kept once it is put down.

use super::Picker;
use crate::windows::hold::Hold;
use windows_sys::Win32::Foundation::POINT;

/// The row being dragged.
pub struct Carried {
    /// Its position among those that match the search.
    position: usize,
    /// Which choice it was as it was taken up.
    from: Option<usize>,
    pointer: POINT,
    _hold: Hold,
}

impl Picker<'_> {
    /// Take up the row whose handle is at `point`; whether one is.
    pub(super) fn take_up(&self, point: POINT) -> bool {
        self.put_down();
        let place = self.layout.get().handle_at(point);
        let view = self.rows.borrow().view;
        let Some(position) = place.and_then(|place| view.row_at(place)) else {
            return false;
        };
        let carried = Carried {
            position,
            from: self.rows.borrow().choice_at(position),
            pointer: point,
            _hold: self.window.hold_pointer(),
        };
        self.carried.replace(Some(carried));
        self.show(view.highlight(position));
        true
    }

    /// Have the row that is dragged, if any, follow the pointer to `point`.
    pub(super) fn carry_to(&self, point: POINT) {
        if let Some(carried) = &mut *self.carried.borrow_mut() {
            carried.pointer = point;
        }
        let nearest = self.layout.get().nearest_to(point.y);
        let onto = self.rows.borrow().view.row_at(nearest);
        self.move_carried(|position| onto.unwrap_or(position));
    }

    /// Move the row one further while it is held above or below the others,
    /// which brings those out of view under it.
    pub(super) fn carry_on(&self) {
        let past = |carried: &Carried| self.layout.get().beyond_the_rows(carried.pointer.y);
        let rows = self.carried.borrow().as_ref().map_or(0, past);
        self.move_carried(|position| position.saturating_add_signed(rows));
    }

    /// Leave the row that is dragged, if any, where it is, and keep the order
    /// if that changed; whether there was one.
    pub(super) fn put_down(&self) -> bool {
        // Letting go of the pointer leads here again, with nothing carried.
        let Some(Carried { position, from, .. }) = self.carried.take() else {
            return false;
        };
        let rows = self.rows.borrow();
        if rows.choice_at(position) != from {
            self.keep_order.get()(rows.choices());
        }
        true
    }

    /// Move the row that is dragged, if any, `to` another position from its
    /// own.
    fn move_carried(&self, to: impl Fn(usize) -> usize) {
        let mut carried = self.carried.borrow_mut();
        let Some(carried) = carried.as_mut() else {
            return;
        };
        let onto = to(carried.position);
        if self.rows.borrow_mut().move_row(carried.position, onto) {
            carried.position = onto;
            self.window.redraw();
        }
    }
}
