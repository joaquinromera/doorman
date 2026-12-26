//! The picture at the start of a row: the browser's icon, or for a profile
//! its photo or initial in a circle, with the browser's icon smaller on the
//! corner.

use super::{
    browser_icon::BrowserIcon,
    circle::{self, Photo},
    fonts::Fonts,
    layout::Layout,
    wide,
};
use doorman::{
    choice::{Choice, Picture},
    initial::{NEUTRAL, first_letter, text_color_on},
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use windows_sys::Win32::{
    Foundation::RECT,
    Graphics::Gdi::{
        DT_CENTER, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DrawTextW, HDC, SelectObject,
        SetTextColor,
    },
};

/// The pictures drawn so far, each read once though many rows may show it
/// and each is drawn again with every key.
#[derive(Default)]
pub struct Pictures {
    /// By the browser's program and how big they are.
    icons: Kept<(String, i32), BrowserIcon>,
    /// By their file. None for one that cannot be read.
    photos: Kept<String, Option<Photo>>,
}

impl Pictures {
    /// Draw the picture of `choice` over `area`, a square.
    pub fn draw(&self, canvas: HDC, choice: &Choice, area: RECT, layout: &Layout, fonts: &Fonts) {
        let Some(picture) = &choice.picture else {
            return self.draw_icon(canvas, &choice.app, &area);
        };
        if !self.draw_photo(canvas, picture, &area) {
            let color = match picture {
                Picture::Initial(color) => color.unwrap_or(NEUTRAL),
                _ => NEUTRAL,
            };
            circle::fill(canvas, &area, color);
            write_initial(canvas, choice.title(), area, text_color_on(color), fonts);
        }
        self.draw_icon(canvas, &choice.app, &layout.badge(&area));
    }

    fn draw_icon(&self, canvas: HDC, program: &str, area: &RECT) {
        let side = area.right - area.left;
        let read = || BrowserIcon::of(program, side);
        self.icons
            .get((program.into(), side), read)
            .draw(canvas, area);
    }

    /// Draw `picture` if it is a photo that can be read. Whether it was.
    fn draw_photo(&self, canvas: HDC, picture: &Picture, area: &RECT) -> bool {
        let Picture::Photo(path) = picture else {
            return false;
        };
        let read = || Photo::open(path, area.right - area.left);
        let photo = self.photos.get(path.clone(), read);
        photo.as_ref().as_ref().is_some_and(|photo| {
            photo.fill(canvas, area);
            true
        })
    }
}

/// The first letter of `name` in the middle of `area`.
fn write_initial(canvas: HDC, name: &str, mut area: RECT, argb: u32, fonts: &Fonts) {
    let letter = wide(&first_letter(name));
    let how = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
    // SAFETY: `letter` ends in a zero, which -1 says, and outlives the call.
    unsafe {
        SelectObject(canvas, fonts.initial);
        // Black or white, the same in either order of the colors.
        SetTextColor(canvas, argb & 0xFF_FFFF);
        DrawTextW(canvas, letter.as_ptr(), -1, &mut area, how);
    }
}

/// Things made once and kept by what they were made of.
struct Kept<Of, Made>(RefCell<HashMap<Of, Rc<Made>>>);

impl<Of, Made> Default for Kept<Of, Made> {
    fn default() -> Self {
        Self(RefCell::default())
    }
}

impl<Of: Eq + std::hash::Hash, Made> Kept<Of, Made> {
    fn get(&self, of: Of, make: impl FnOnce() -> Made) -> Rc<Made> {
        let mut kept = self.0.borrow_mut();
        kept.entry(of).or_insert_with(|| Rc::new(make())).clone()
    }
}

#[cfg(test)]
mod tests;
