//! Where things are in the picker, in pixels of a screen with some scale.

use super::view::View;
use windows_sys::Win32::Foundation::{POINT, RECT};

// In pixels of a screen at 100%, which has 96 to the inch.
const UNSCALED_DPI: i32 = 96;
const WIDTH: i32 = 600;
const MARGIN: i32 = 12;
const SEARCH: i32 = 40;
/// The text in the search field, in the middle of that.
const SEARCH_TEXT: i32 = 28;
const LINK: i32 = 28;
/// Between the link and the rows, with a line in the middle.
const GAP: i32 = 13;
const ROWS: i32 = MARGIN + SEARCH + LINK + GAP;
const ROW: i32 = 56;
/// What a row keeps at its right for the keys that open it.
const HINT: i32 = 48;
/// How wide the mark is that says which of the rows are in view.
const THUMB: i32 = 4;
/// Between the edge of a row and its text.
const INDENT: i32 = 12;
/// Above and below the two lines of a row.
const EDGE: i32 = 7;
/// Where the upper line ends, from the top of its row.
const UPPER_LINE: i32 = 31;

#[derive(Clone, Copy)]
pub struct Layout {
    dpi: i32,
    /// How many rows there is room for, at least one: with no row, what
    /// says so takes its place.
    places: i32,
}

impl Layout {
    pub fn new(dpi: u32, rows_shown: usize) -> Self {
        let places = rows_shown.max(1) as i32;
        Self {
            dpi: dpi as i32,
            places,
        }
    }

    /// The same with room for other rows.
    pub fn with_rows(self, rows_shown: usize) -> Self {
        Self::new(self.dpi as u32, rows_shown)
    }

    /// How many rows fit in `height` pixels, along with the rest.
    pub fn rows_fitting(dpi: u32, height: i32) -> usize {
        let one = Self::new(dpi, 1);
        let left = height - (one.height() - one.scaled(ROW));
        (left / one.scaled(ROW)).max(0) as usize
    }

    /// `pixels` at 100%, at this scale.
    pub fn scaled(&self, pixels: i32) -> i32 {
        pixels * self.dpi / UNSCALED_DPI
    }

    pub fn width(&self) -> i32 {
        self.scaled(WIDTH)
    }

    pub fn height(&self) -> i32 {
        self.row(self.places - 1).bottom + self.scaled(MARGIN)
    }

    /// The window, in the middle of `area`.
    pub fn centered_in(&self, area: &RECT) -> RECT {
        let (width, height) = (self.width(), self.height());
        let left = area.left + (area.right - area.left - width) / 2;
        let top = area.top + (area.bottom - area.top - height) / 2;
        RECT {
            left,
            top,
            right: left + width,
            bottom: top + height,
        }
    }

    /// What is typed to search, at the top.
    pub fn search(&self) -> RECT {
        let above = (SEARCH - SEARCH_TEXT) / 2;
        self.indented(self.across(MARGIN + above, SEARCH_TEXT))
    }

    /// The link being opened, under the search.
    pub fn link(&self) -> RECT {
        self.indented(self.across(MARGIN + SEARCH, LINK))
    }

    /// The line between the link and the rows.
    pub fn line(&self) -> RECT {
        self.across(ROWS - GAP / 2 - 1, 1)
    }

    /// The row at `position` in view, from its left to its right edge.
    pub fn row(&self, position: i32) -> RECT {
        let first = self.across(ROWS, ROW);
        let down = position * self.scaled(ROW);
        RECT {
            top: first.top + down,
            bottom: first.bottom + down,
            ..first
        }
    }

    /// `area` without the space kept left and right of a text.
    pub fn indented(&self, area: RECT) -> RECT {
        RECT {
            left: area.left + self.scaled(INDENT),
            right: area.right - self.scaled(INDENT),
            ..area
        }
    }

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

    /// The mark right of the rows that is to them as those in `view` are to
    /// all there are.
    pub fn thumb(&self, view: &View) -> RECT {
        let (top, bottom) = (self.row(0).top, self.row(self.places - 1).bottom);
        let at = |row: usize| top + (bottom - top) * row as i32 / view.rows() as i32;
        let left = self.scaled(WIDTH - (MARGIN + THUMB) / 2);
        RECT {
            left,
            top: at(view.in_view().start),
            right: left + self.scaled(THUMB),
            bottom: at(view.in_view().end),
        }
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

    /// The position of the row at `point`, if one is there.
    pub fn row_at(&self, point: POINT) -> Option<usize> {
        let holds = |area: RECT| {
            (area.left..area.right).contains(&point.x) && (area.top..area.bottom).contains(&point.y)
        };
        let position = (0..self.places).find(|&position| holds(self.row(position)))?;
        Some(position as usize)
    }

    /// From one margin to the other, `height` tall and `top` from the top.
    fn across(&self, top: i32, height: i32) -> RECT {
        let top = self.scaled(top);
        RECT {
            left: self.scaled(MARGIN),
            top,
            right: self.scaled(WIDTH - MARGIN),
            bottom: top + self.scaled(height),
        }
    }
}

#[cfg(test)]
mod tests;
