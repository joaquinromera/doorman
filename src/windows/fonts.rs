//! The fonts of the picker, at the scale of its screen.

use super::{layout::Layout, wide};
use windows_sys::Win32::Graphics::Gdi::{
    CLEARTYPE_QUALITY, CreateFontW, DEFAULT_CHARSET, DeleteObject, FW_NORMAL, HFONT,
};

/// Windows' own, on every Windows that Rust programs run on.
const FACE: &str = "Segoe UI";

pub struct Fonts {
    pub title: HFONT,
    pub small: HFONT,
}

impl Fonts {
    pub fn new(layout: &Layout) -> Self {
        let sized = |pixels| font(layout.scaled(pixels));
        Self {
            title: sized(16),
            small: sized(12),
        }
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        // SAFETY: made in `new`, and nothing draws with them any more.
        unsafe {
            DeleteObject(self.title);
            DeleteObject(self.small);
        }
    }
}

/// The font whose letters are `size` pixels tall, not counting the space
/// above them, which a negative height asks for.
pub fn font(size: i32) -> HFONT {
    let (face, weight) = (wide(FACE), FW_NORMAL as i32);
    let (charset, quality) = (DEFAULT_CHARSET as u32, CLEARTYPE_QUALITY as u32);
    // SAFETY: `face` ends in a zero and outlives the call.
    unsafe {
        CreateFontW(
            -size,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            charset,
            0,
            0,
            quality,
            0,
            face.as_ptr(),
        )
    }
}

#[cfg(test)]
pub mod tests {
    use super::{super::testing::one_at_a_time, *};
    use windows_sys::Win32::Graphics::Gdi::{GetObjectW, LOGFONTW};

    /// The height and the face of `font`, unless it was freed.
    pub fn height_and_face(font: HFONT) -> Option<(i32, String)> {
        let mut about = LOGFONTW::default();
        let size = size_of::<LOGFONTW>() as i32;
        // SAFETY: `about` is of the size given.
        let known = unsafe { GetObjectW(font, size, (&raw mut about).cast()) } != 0;
        let face = String::from_utf16_lossy(&about.lfFaceName);
        let face = face.split('\0').next().unwrap_or_default();
        known.then(|| (about.lfHeight, face.into()))
    }

    #[test]
    fn makes_fonts_for_the_scale_of_the_screen_and_frees_them() {
        let _alone = one_at_a_time();
        let fonts = Fonts::new(&Layout::new(144, 1));
        let made = [fonts.title, fonts.small];
        let sized = |height| Some((height, FACE.to_string()));
        assert_eq!(made.map(height_and_face), [sized(-24), sized(-18)]);
        drop(fonts);
        assert_eq!(made.map(height_and_face), [None, None]);
    }
}
