//! What the mouse does over the rows.

use std::cell::Cell;
use windows_sys::Win32::{
    Foundation::{LPARAM, POINT, WPARAM},
    UI::WindowsAndMessaging::WHEEL_DELTA,
};

#[derive(Default)]
pub struct Pointer {
    /// The row a click started on.
    pressed: Cell<Option<usize>>,
    /// How far the wheel was turned since the last whole notch. Touchpads and
    /// some wheels turn it by less at a time.
    turned: Cell<i32>,
}

impl Pointer {
    pub fn press(&self, row: Option<usize>) {
        self.pressed.set(row);
    }

    /// The row clicked: the one the button went down on, if it is `row` that
    /// it goes up on.
    pub fn release(&self, row: Option<usize>) -> Option<usize> {
        self.pressed.take().filter(|&pressed| row == Some(pressed))
    }

    /// How many rows down the wheel moves them, with what a message packs
    /// into `wparam`. Up if negative.
    pub fn turn_wheel(&self, wparam: WPARAM) -> i32 {
        let turned = self.turned.get() + i32::from((wparam >> 16) as i16);
        let notch = WHEEL_DELTA as i32;
        self.turned.set(turned % notch);
        // Away from the user is up.
        -(turned / notch)
    }
}

/// Where in the window the pointer is, which a message packs into `lparam`.
pub fn place(lparam: LPARAM) -> POINT {
    let [x, y] = [lparam, lparam >> 16].map(|packed| i32::from(packed as i16));
    POINT { x, y }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_is_on_the_row_it_started_and_ended_on() {
        let pointer = Pointer::default();
        let clicked = |down, up| {
            pointer.press(down);
            pointer.release(up)
        };
        assert_eq!(clicked(Some(2), Some(2)), Some(2));
        assert_eq!(clicked(Some(2), Some(1)), None);
        assert_eq!(clicked(None, Some(1)), None);
        assert_eq!(clicked(Some(2), None), None);
        assert_eq!(pointer.release(Some(2)), None, "it was over");
    }

    #[test]
    fn a_notch_of_the_wheel_is_a_row_however_it_comes() {
        let pointer = Pointer::default();
        let turn = |by: i16| pointer.turn_wheel((by as u16 as WPARAM) << 16);
        assert_eq!([turn(120), turn(-240)], [-1, 2]);
        assert_eq!([turn(-50), turn(-50), turn(-50)], [0, 0, 1]);
        assert_eq!([turn(-90), turn(120)], [1, -1]);
    }

    #[test]
    fn a_place_can_be_left_of_the_window_and_above() {
        let at = place((-3_i32 << 16 | (-5_i32 & 0xFFFF)) as LPARAM);
        assert_eq!((at.x, at.y), (-5, -3));
    }
}
