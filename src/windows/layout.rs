//! Where things are in the picker, in pixels of a screen with some scale.

use windows_sys::Win32::Foundation::{POINT, RECT};

// In pixels of a screen at 100%, which has 96 to the inch.
const UNSCALED_DPI: i32 = 96;
const WIDTH: i32 = 600;
const MARGIN: i32 = 12;
const LINK: i32 = 32;
const ROW: i32 = 56;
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

    pub fn height(&self) -> i32 {
        self.row(self.places - 1).bottom + self.scaled(MARGIN)
    }

    /// The window, in the middle of `area`.
    pub fn centered_in(&self, area: &RECT) -> RECT {
        let (width, height) = (self.scaled(WIDTH), self.height());
        let left = area.left + (area.right - area.left - width) / 2;
        let top = area.top + (area.bottom - area.top - height) / 2;
        RECT {
            left,
            top,
            right: left + width,
            bottom: top + height,
        }
    }

    /// The link being opened, above the rows.
    pub fn link(&self) -> RECT {
        self.indented(self.across(MARGIN, LINK))
    }

    /// The row at `position` in view, from its left to its right edge.
    pub fn row(&self, position: i32) -> RECT {
        let first = self.across(MARGIN + LINK, ROW);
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
mod tests {
    use super::*;

    fn sides(area: RECT) -> [i32; 4] {
        [area.left, area.top, area.right, area.bottom]
    }

    #[test]
    fn puts_the_rows_under_the_link_and_grows_with_the_scale() {
        let plain = Layout::new(96, 3);
        assert_eq!(sides(plain.link()), [24, 12, 576, 44]);
        assert_eq!(sides(plain.row(0)), [12, 44, 588, 100]);
        assert_eq!(sides(plain.row(2)), [12, 156, 588, 212]);
        assert_eq!(plain.height(), 224);
        let half_as_big_again = Layout::new(144, 3);
        assert_eq!(sides(half_as_big_again.row(2)), [18, 234, 882, 318]);
        assert_eq!(half_as_big_again.height(), 336);
    }

    #[test]
    fn puts_two_lines_in_a_row_one_right_under_the_other() {
        let layout = Layout::new(144, 3);
        let (upper, lower) = layout.lines(layout.row(1));
        assert_eq!(sides(upper), [18, 160, 882, 196]);
        assert_eq!(sides(lower), [18, 196, 882, 224]);
    }

    #[test]
    fn keeps_a_place_for_what_is_said_without_rows() {
        assert_eq!(Layout::new(96, 0).height(), Layout::new(96, 1).height());
    }

    #[test]
    fn finds_as_many_rows_as_fit() {
        let height = Layout::new(144, 4).height();
        assert_eq!(Layout::rows_fitting(144, height), 4);
        assert_eq!(Layout::rows_fitting(144, height - 1), 3);
        assert_eq!(Layout::rows_fitting(144, 10), 0);
    }

    #[test]
    fn is_in_the_middle_of_a_screen_wherever_that_is() {
        let screen = RECT {
            left: -1000,
            top: 100,
            right: 0,
            bottom: 1100,
        };
        let window = Layout::new(96, 3).centered_in(&screen);
        assert_eq!(sides(window), [-800, 488, -200, 712]);
    }

    #[test]
    fn tells_the_row_at_a_point() {
        let layout = Layout::new(96, 3);
        let row_at = |x, y| layout.row_at(POINT { x, y });
        assert_eq!([row_at(12, 44), row_at(587, 99)], [Some(0); 2]);
        assert_eq!(row_at(300, 100), Some(1));
        assert_eq!(row_at(300, 211), Some(2));
        let beside = [(11, 60), (588, 60), (300, 43), (300, 212)];
        assert_eq!(beside.map(|(x, y)| row_at(x, y)), [None; 4]);
    }
}
