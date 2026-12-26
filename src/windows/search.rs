//! The search field: a text field of Windows' own, so typing, selecting and
//! pasting go as in other programs.

use super::{
    colors::{self, Colors},
    fonts,
    hint::{self, HINT},
    wide,
};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{COLORREF, HWND, RECT},
    Graphics::Gdi::{
        DeleteObject, FW_NORMAL, HBRUSH, HDC, HFONT, InvalidateRect, SetBkColor, SetTextColor,
    },
    UI::{
        Controls::{EM_SETCUEBANNER, EM_SETMARGINS},
        Input::KeyboardAndMouse::SetFocus,
        WindowsAndMessaging::{
            CreateWindowExW, EC_LEFTMARGIN, EC_RIGHTMARGIN, ES_AUTOHSCROLL, GetWindowTextLengthW,
            GetWindowTextW, SendMessageW, WM_SETFONT, WS_CHILD, WS_VISIBLE,
        },
    },
};

/// Goes with the window it is in, which has to go first: it draws with the
/// font.
pub struct Search {
    field: HWND,
    font: HFONT,
}

impl Search {
    /// One over `area` of `window`, with letters `size` pixels tall.
    pub fn new(window: HWND, area: &RECT, size: i32) -> Self {
        let (class, none) = (wide("EDIT"), null_mut());
        let style = WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32;
        // SAFETY: `class` ends in a zero and outlives the call.
        let field = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                null(),
                style,
                area.left,
                area.top,
                area.right - area.left,
                area.bottom - area.top,
                window,
                none,
                none,
                null(),
            )
        };
        assert!(!field.is_null(), "Windows made no search field");
        let (font, hint) = (fonts::font(size, FW_NORMAL), wide(HINT));
        // SAFETY: `hint` ends in a zero and is copied, and `font` is freed
        // after the field is gone.
        unsafe {
            SendMessageW(field, WM_SETFONT, font as usize, 0);
            // None, to line up with the link below.
            SendMessageW(
                field,
                EM_SETMARGINS,
                (EC_LEFTMARGIN | EC_RIGHTMARGIN) as usize,
                0,
            );
            // 1 keeps it until something is typed, though the field has the
            // keyboard.
            SendMessageW(field, EM_SETCUEBANNER, 1, hint.as_ptr() as isize);
        }
        Self { field, font }
    }

    /// Have what is typed go there.
    pub fn take_keys(&self) {
        // SAFETY: a window of this same thread.
        unsafe { SetFocus(self.field) };
    }

    /// Have the hint in a color to read on a dark field.
    pub fn color_hint(&self, color: COLORREF) {
        hint::color(self.field, color);
    }

    /// Have all of it drawn again.
    pub fn redraw(&self) {
        // SAFETY: no area stands for all of it.
        unsafe { InvalidateRect(self.field, null(), 1) };
    }

    /// Set the colors it is about to draw with on `canvas`; what fills it.
    pub fn color(canvas: HDC, colors: &Colors) -> HBRUSH {
        // SAFETY: `canvas` is being drawn on.
        unsafe {
            SetTextColor(canvas, colors.text);
            SetBkColor(canvas, colors.background);
        }
        colors::brush(canvas, colors.background)
    }

    pub fn text(&self) -> String {
        // SAFETY: `text` is as long as said, with the zero at its end.
        unsafe {
            let len = GetWindowTextLengthW(self.field) + 1;
            let mut text = vec![0u16; len as usize];
            let copied = GetWindowTextW(self.field, text.as_mut_ptr(), len);
            String::from_utf16_lossy(&text[..copied as usize])
        }
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        // SAFETY: made in `new`, for the field alone.
        unsafe { DeleteObject(self.font) };
    }
}

#[cfg(test)]
mod tests {
    use super::{
        super::{fonts::tests::height_and_face, testing::one_at_a_time},
        *,
    };
    use windows_sys::Win32::UI::{
        Controls::{EM_GETCUEBANNER, EM_GETMARGINS},
        WindowsAndMessaging::{DestroyWindow, HWND_MESSAGE, WM_GETFONT},
    };

    #[test]
    fn says_what_it_is_for_and_lines_up_and_frees_its_font() {
        let _alone = one_at_a_time();
        let area = RECT {
            left: 0,
            top: 0,
            right: 100,
            bottom: 28,
        };
        let search = Search::new(HWND_MESSAGE, &area, 20);
        let mut hint = [0u16; 32];
        // SAFETY: `hint` is as long as said.
        let (margins, font) = unsafe {
            SendMessageW(
                search.field,
                EM_GETCUEBANNER,
                hint.as_mut_ptr() as usize,
                32,
            );
            let margins = SendMessageW(search.field, EM_GETMARGINS, 0, 0);
            (margins, SendMessageW(search.field, WM_GETFONT, 0, 0))
        };
        assert_eq!(hint[..11], wide(HINT)[..11]);
        assert_eq!(margins, 0);
        let (size, _) = height_and_face(font as HFONT).unwrap();
        assert_eq!(size, -20);
        // SAFETY: made above, by this thread, and what draws with the font.
        unsafe { DestroyWindow(search.field) };
        drop(search);
        assert_eq!(height_and_face(font as HFONT), None);
    }
}
