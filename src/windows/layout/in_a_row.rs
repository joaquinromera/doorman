//! Where things are in one row.

use super::{INDENT, Layout};
use windows_sys::Win32::Foundation::RECT;

/// What a row keeps at its right for the keys that open it.
const HINT: i32 = 48;
/// Above and below the two lines of a row.
const EDGE: i32 = 7;
/// Where the upper line ends, from the top of its row.
const UPPER_LINE: i32 = 31;

impl Layout {
    /// The names in the `area` of a row's text, and right of them the keys
    /// that open it.
    pub fn names_and_hint(&self, area: RECT) -> (RECT, RECT) {
        let middle = area.right - self.scaled(HINT);
        let names = RECT {
            right: middle - self.scaled(INDENT),
            ..area
        };
        let hint = RECT {
            left: middle,
            ..area
        };
        (names, hint)
    }

    /// The two lines of text in a row's `area`, the upper one taller.
    pub fn lines(&self, area: RECT) -> (RECT, RECT) {
        let (edge, middle) = (self.scaled(EDGE), area.top + self.scaled(UPPER_LINE));
        let upper = RECT {
            top: area.top + edge,
            bottom: middle,
            ..area
        };
        let lower = RECT {
            top: middle,
            bottom: area.bottom - edge,
            ..area
        };
        (upper, lower)
    }
}
