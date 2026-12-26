//! Where things are in one row.

use super::{INDENT, Layout};
use windows_sys::Win32::Foundation::{POINT, RECT};

/// What a row keeps at its right for the keys that open it.
const HINT: i32 = 48;
/// Above and below the two lines of a row.
const EDGE: i32 = 7;
/// Where the upper line ends, from the top of its row.
const UPPER_LINE: i32 = 31;

/// How wide and tall the picture is, and the browser's icon on its corner.
const PICTURE: i32 = 36;
const BADGE: i32 = 18;

/// What a row keeps at its right end to be dragged by, and how wide the lines
/// are that show it, in the middle of that.
const GRIP: i32 = 40;
const HANDLE: i32 = 16;
/// Between those lines.
const HANDLE_GAP: i32 = 4;

/// Where the parts of a row are.
pub struct Parts {
    pub picture: RECT,
    pub names: RECT,
    /// The keys that open it.
    pub hint: RECT,
    /// The lines that show where to drag it by.
    pub handle: [RECT; 3],
}

impl Layout {
    /// The parts of the row on `area`.
    pub fn parts(&self, area: &RECT) -> Parts {
        let picture = self.picture(area);
        let text = RECT {
            left: picture.right + self.scaled(INDENT),
            right: self.grip(area).left,
            ..*area
        };
        let (names, hint) = self.names_and_hint(text);
        Parts {
            picture,
            names,
            hint,
            handle: self.handle(&self.grip(area)),
        }
    }

    /// The position of the row whose handle is at `point`, if one is.
    pub fn handle_at(&self, point: POINT) -> Option<usize> {
        let position = self.row_at(point)?;
        let grip = self.grip(&self.row(position as i32));
        (point.x >= grip.left).then_some(position)
    }

    fn picture(&self, area: &RECT) -> RECT {
        let (left, side) = (area.left + self.scaled(INDENT), self.scaled(PICTURE));
        let top = (area.top + area.bottom - side) / 2;
        RECT {
            left,
            top,
            right: left + side,
            bottom: top + side,
        }
    }

    fn grip(&self, area: &RECT) -> RECT {
        let left = area.right - self.scaled(GRIP);
        RECT { left, ..*area }
    }

    fn handle(&self, grip: &RECT) -> [RECT; 3] {
        let (width, thick) = (self.scaled(HANDLE), self.scaled(1));
        let left = (grip.left + grip.right - width) / 2;
        let middle = (grip.top + grip.bottom - thick) / 2;
        [-1, 0, 1].map(|line| {
            let top = middle + line * self.scaled(HANDLE_GAP);
            RECT {
                left,
                top,
                right: left + width,
                bottom: top + thick,
            }
        })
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
