//! Where things are in one row.

use super::{INDENT, Layout};
use windows_sys::Win32::Foundation::RECT;

/// What a row keeps at its right for the keys that open it.
const HINT: i32 = 48;
/// Above and below the two lines of a row.
const EDGE: i32 = 7;
/// Where the upper line ends, from the top of its row.
const UPPER_LINE: i32 = 31;

/// How wide and tall the picture is, and the browser's icon on its corner.
const PICTURE: i32 = 36;
const BADGE: i32 = 18;

impl Layout {
    /// The picture, the names and the keys that open it, in the row on
    /// `area`.
    pub fn parts(&self, area: &RECT) -> (RECT, RECT, RECT) {
        let area = self.indented(*area);
        let side = self.scaled(PICTURE);
        let top = area.top + (area.bottom - area.top - side) / 2;
        let picture = RECT {
            top,
            right: area.left + side,
            bottom: top + side,
            ..area
        };
        let text = RECT {
            left: picture.right + self.scaled(INDENT),
            ..area
        };
        let (names, hint) = self.names_and_hint(text);
        (picture, names, hint)
    }

    /// The browser's icon on the lower right corner of `picture`, a little
    /// past it.
    pub fn badge(&self, picture: &RECT) -> RECT {
        let (side, past) = (self.scaled(BADGE), self.scaled(3));
        let (right, bottom) = (picture.right + past, picture.bottom + past);
        RECT {
            left: right - side,
            top: bottom - side,
            right,
            bottom,
        }
    }

    /// The names in the `area` of a row's text, and right of them the keys
    /// that open it.
    fn names_and_hint(&self, area: RECT) -> (RECT, RECT) {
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
