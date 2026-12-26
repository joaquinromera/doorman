//! Drawing the picker, but for the search field, which draws itself: the link
//! being opened, then the rows in view with the keys that open them, in the
//! colors Windows is set to, contrast themes included.

use super::{
    fonts::Fonts,
    layout::{Layout, Parts},
    pictures::Pictures,
    rows::Rows,
    wide,
};
use doorman::{choice::Choice, no_rows, row_digits};
use windows_sys::Win32::{
    Foundation::RECT,
    Graphics::Gdi::{
        COLOR_3DLIGHT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW,
        COLOR_WINDOWTEXT, DRAW_TEXT_FORMAT, DT_END_ELLIPSIS, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
        DT_VCENTER, DT_WORDBREAK, DrawTextW, FillRect, GetSysColor, GetSysColorBrush, HDC, HFONT,
        SYS_COLOR_INDEX, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
    },
};

/// More of a link than ever fits, as Windows takes long over a longer one.
const MOST_OF_A_LINK: usize = 300;

const ONE_LINE: DRAW_TEXT_FORMAT = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX;

/// What the picker shows.
pub struct Scene<'a> {
    pub url: &'a str,
    pub rows: &'a Rows<'a>,
    pub layout: &'a Layout,
    pub fonts: &'a Fonts,
    pub pictures: &'a Pictures,
}

impl Scene<'_> {
    /// Draw all of it on `canvas`, over `area`, the whole window.
    pub fn draw(&self, canvas: HDC, area: &RECT) {
        fill(canvas, area, COLOR_WINDOW);
        // SAFETY: `canvas` is being drawn on, as in all of this file.
        unsafe { SetBkMode(canvas, TRANSPARENT as i32) };
        let link: String = self.url.chars().take(MOST_OF_A_LINK).collect();
        let grey = Ink(self.fonts.small, COLOR_GRAYTEXT);
        write(canvas, &link, self.layout.link(), grey, ONE_LINE);
        fill(canvas, &self.layout.line(), COLOR_3DLIGHT);
        if self.rows.view.rows() == 0 {
            return self.explain_no_rows(canvas);
        }
        for (place, (position, choice)) in self.rows.in_view().enumerate() {
            self.draw_row(canvas, self.layout.row(place as i32), position, choice);
        }
        if self.rows.view.scrolls() {
            fill(canvas, &self.layout.thumb(&self.rows.view), COLOR_GRAYTEXT);
        }
    }

    fn explain_no_rows(&self, canvas: HDC) {
        let why = no_rows::explanation(self.rows.choices());
        let ink = Ink(self.fonts.title, COLOR_WINDOWTEXT);
        let place = self.layout.indented(self.layout.row(0));
        write(canvas, &why, place, ink, DT_WORDBREAK | DT_NOPREFIX);
    }

    /// Draw the row of `choice`, at `position` among all that match, on
    /// `area`.
    fn draw_row(&self, canvas: HDC, area: RECT, position: usize, choice: &Choice) {
        let mut colors = [COLOR_WINDOWTEXT, COLOR_GRAYTEXT];
        if self.rows.view.highlighted() == Some(position) {
            fill(canvas, &area, COLOR_HIGHLIGHT);
            colors = [COLOR_HIGHLIGHTTEXT; 2];
        }
        let Parts {
            picture,
            names,
            hint,
            handle,
        } = self.layout.parts(&area);
        self.pictures
            .draw(canvas, choice, picture, self.layout, self.fonts);
        self.write_names(canvas, choice, names, colors);
        handle.iter().for_each(|line| fill(canvas, line, colors[1]));
        if let Some(digit) = row_digits::digit(position) {
            let ink = Ink(self.fonts.small, colors[1]);
            write(
                canvas,
                &format!("Ctrl+{digit}"),
                hint,
                ink,
                ONE_LINE | DT_RIGHT,
            );
        }
    }

    /// The title of `choice` over its subtitle, or alone in the middle.
    fn write_names(
        &self,
        canvas: HDC,
        choice: &Choice,
        area: RECT,
        [title, subtitle]: [SYS_COLOR_INDEX; 2],
    ) {
        let title = Ink(self.fonts.title, title);
        if choice.subtitle().is_empty() {
            return write(canvas, choice.title(), area, title, ONE_LINE);
        }
        let (upper, lower) = self.layout.lines(area);
        write(canvas, choice.title(), upper, title, ONE_LINE);
        let subtitle = Ink(self.fonts.small, subtitle);
        write(canvas, choice.subtitle(), lower, subtitle, ONE_LINE);
    }
}

/// The font and the color of a text.
#[derive(Clone, Copy)]
struct Ink(HFONT, SYS_COLOR_INDEX);

fn fill(canvas: HDC, area: &RECT, color: SYS_COLOR_INDEX) {
    // SAFETY: the brush belongs to Windows and is not to be freed.
    unsafe { FillRect(canvas, area, GetSysColorBrush(color)) };
}

fn write(canvas: HDC, text: &str, mut area: RECT, Ink(font, color): Ink, how: DRAW_TEXT_FORMAT) {
    let text = wide(text);
    // SAFETY: `text` ends in a zero, which -1 says, and outlives the call.
    unsafe {
        SelectObject(canvas, font);
        SetTextColor(canvas, GetSysColor(color));
        DrawTextW(canvas, text.as_ptr(), -1, &mut area, how);
    }
}

#[cfg(test)]
mod tests;
