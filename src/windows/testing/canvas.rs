//! A picture in memory, drawn on as the screen is, to look at afterwards.

use std::{collections::HashSet, ops::Range, slice};
use windows_sys::Win32::{
    Foundation::{COLORREF, RECT},
    Graphics::Gdi::{
        BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
        DeleteDC, DeleteObject, GdiFlush, HBITMAP, HDC, SelectObject,
    },
};

/// Something to draw on that is not on the screen.
pub struct Canvas {
    pub dc: HDC,
    bitmap: HBITMAP,
    /// Where Windows keeps the pixels, line by line from the top.
    bits: *const u32,
    width: i32,
    height: i32,
}

impl Canvas {
    pub fn new(width: i32, height: i32) -> Self {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let (none, mut bits) = (std::ptr::null_mut(), std::ptr::null_mut());
        // SAFETY: freed when dropped, and only drawn on by one thread.
        let (dc, bitmap) = unsafe {
            let dc = CreateCompatibleDC(none);
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, none, 0);
            SelectObject(dc, bitmap);
            (dc, bitmap)
        };
        assert!(!bitmap.is_null());
        Self {
            dc,
            bitmap,
            bits: bits.cast(),
            width,
            height,
        }
    }

    pub fn area(&self) -> RECT {
        RECT {
            left: 0,
            top: 0,
            right: self.width,
            bottom: self.height,
        }
    }

    /// The color of a pixel, as Windows gives those it is set to.
    pub fn color(&self, x: i32, y: i32) -> COLORREF {
        let pixel = RECT {
            left: x,
            top: y,
            right: x + 1,
            bottom: y + 1,
        };
        self.pixels(pixel)[0]
    }

    /// The colors in `area`, line by line. Read from memory: asking Windows
    /// for each one takes seconds over a picture.
    pub fn pixels(&self, area: RECT) -> Vec<COLORREF> {
        assert!(area.left >= 0 && area.right <= self.width);
        assert!(area.top >= 0 && area.bottom <= self.height);
        // SAFETY: as many as the bitmap has, once all that was drawn is in it.
        let all = unsafe {
            GdiFlush();
            slice::from_raw_parts(self.bits, (self.width * self.height) as usize)
        };
        let line = |y| (area.left..area.right).map(move |x| all[(y * self.width + x) as usize]);
        let pixels = (area.top..area.bottom).flat_map(line);
        pixels.map(color_of).collect()
    }

    pub fn colors(&self, area: RECT) -> HashSet<COLORREF> {
        self.pixels(area).into_iter().collect()
    }

    /// From the first to past the last line of pixels in `area` with
    /// anything drawn on it, counted from its top.
    pub fn lines_with_text(&self, area: RECT) -> Range<i32> {
        let written: Vec<_> = self.written(area).collect();
        written[0]..written[written.len() - 1] + 1
    }

    /// How many lines of pixels among `lines` of `area` have nothing on them.
    pub fn lines_without_text(&self, area: RECT, lines: Range<i32>) -> usize {
        let written = self.written(area).filter(|line| lines.contains(line));
        lines.len() - written.count()
    }

    fn written(&self, area: RECT) -> impl Iterator<Item = i32> {
        let line = move |y| RECT {
            top: area.top + y,
            bottom: area.top + y + 1,
            ..area
        };
        (0..area.bottom - area.top).filter(move |&y| self.colors(line(y)).len() > 1)
    }
}

/// The color of a pixel in memory, which has red and blue the other way round.
fn color_of(pixel: u32) -> COLORREF {
    let [_, red, green, blue] = pixel.to_be_bytes();
    COLORREF::from_be_bytes([0, blue, green, red])
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: made in `new`.
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bitmap);
        }
    }
}
