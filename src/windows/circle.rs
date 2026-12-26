//! Circles with smooth edges, filled with a color or a photo. Drawn with
//! GDI+, as plain GDI leaves their edges jagged.

use super::wide;
use std::{
    ptr::{null, null_mut},
    sync::Once,
};
use windows_sys::Win32::{
    Foundation::RECT,
    Graphics::{
        Gdi::HDC,
        GdiPlus::{
            GdipCreateBitmapFromScan0, GdipCreateFromHDC, GdipCreateSolidFill, GdipCreateTexture,
            GdipDeleteBrush, GdipDeleteGraphics, GdipDisposeImage, GdipDrawImageRectI,
            GdipFillEllipseI, GdipGetImageGraphicsContext, GdipLoadImageFromFile,
            GdipResetTextureTransform, GdipSetInterpolationMode, GdipSetPixelOffsetMode,
            GdipSetSmoothingMode, GdipTranslateTextureTransform, GdiplusStartup,
            GdiplusStartupInput, GpBrush, GpGraphics, GpImage, GpTexture,
            InterpolationModeHighQualityBicubic, MatrixOrderPrepend, PixelOffsetModeHalf,
            SmoothingModeAntiAlias, WrapModeClamp,
        },
    },
};

/// Four bytes to a pixel, the colors multiplied by the alpha already. The
/// bindings leave the names of these out.
const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E_200B;

/// Fill the circle within `area`, a square, with a color.
pub fn fill(canvas: HDC, area: &RECT, argb: u32) {
    start();
    let mut brush = null_mut();
    // SAFETY: a brush made here, used here and freed here.
    unsafe {
        GdipCreateSolidFill(argb, &mut brush);
        fill_with(canvas, area, brush.cast());
        GdipDeleteBrush(brush.cast());
    }
}

/// A photo to fill circles of one size with.
pub struct Photo(*mut GpTexture);

impl Photo {
    /// The photo in the file at `path`, for a circle `side` pixels across.
    /// None if there is no picture Windows can read. The file is closed
    /// again by then, for its browser to write.
    pub fn open(path: &str, side: i32) -> Option<Self> {
        start();
        let (path, mut full, mut texture) = (wide(path), null_mut(), null_mut());
        // SAFETY: `path` ends in a zero, and each picture is freed once
        // copied. The texture is a copy too.
        unsafe {
            if GdipLoadImageFromFile(path.as_ptr(), &mut full) != 0 {
                return None;
            }
            let scaled = scaled(full, side);
            GdipDisposeImage(full);
            GdipCreateTexture(scaled, WrapModeClamp, &mut texture);
            GdipDisposeImage(scaled);
        }
        (!texture.is_null()).then_some(Self(texture))
    }

    /// Fill the circle within `area` of `canvas`, of the size it is for.
    pub fn fill(&self, canvas: HDC, area: &RECT) {
        let (x, y) = (area.left as f32, area.top as f32);
        // SAFETY: the texture is there until dropped.
        unsafe {
            GdipResetTextureTransform(self.0);
            GdipTranslateTextureTransform(self.0, x, y, MatrixOrderPrepend);
            fill_with(canvas, area, self.0.cast());
        }
    }
}

impl Drop for Photo {
    fn drop(&mut self) {
        // SAFETY: made in `open`, and nothing draws with it any more.
        unsafe { GdipDeleteBrush(self.0.cast()) };
    }
}

/// Have GDI+ ready. It stays so until the program ends, which cleans up.
fn start() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let how = GdiplusStartupInput {
            GdiplusVersion: 1,
            ..Default::default()
        };
        let mut token = 0;
        // SAFETY: asks for nothing that needs the output left out here.
        unsafe { GdiplusStartup(&mut token, &how, null_mut()) };
    });
}

/// A copy of `image`, `side` pixels wide and tall.
///
/// # Safety
/// `image` has to be one of GDI+, and what is given has to be freed.
unsafe fn scaled(image: *mut GpImage, side: i32) -> *mut GpImage {
    let (mut copy, mut graphics) = (null_mut(), null_mut());
    // SAFETY: what is drawn on is made here.
    unsafe {
        GdipCreateBitmapFromScan0(side, side, 0, PIXEL_FORMAT_32BPP_PARGB, null(), &mut copy);
        GdipGetImageGraphicsContext(copy.cast(), &mut graphics);
        GdipSetInterpolationMode(graphics, InterpolationModeHighQualityBicubic);
        GdipSetPixelOffsetMode(graphics, PixelOffsetModeHalf);
        GdipDrawImageRectI(graphics, image, 0, 0, side, side);
        GdipDeleteGraphics(graphics);
    }
    copy.cast()
}

/// # Safety
/// `brush` has to be one of GDI+.
unsafe fn fill_with(canvas: HDC, area: &RECT, brush: *mut GpBrush) {
    let mut graphics: *mut GpGraphics = null_mut();
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    // SAFETY: made and freed here, before anything else draws on `canvas`.
    unsafe {
        GdipCreateFromHDC(canvas, &mut graphics);
        GdipSetSmoothingMode(graphics, SmoothingModeAntiAlias);
        // Pixels start at whole numbers, for as much of the edge on each side.
        GdipSetPixelOffsetMode(graphics, PixelOffsetModeHalf);
        GdipFillEllipseI(graphics, brush, area.left, area.top, width, height);
        GdipDeleteGraphics(graphics);
    }
}

#[cfg(test)]
mod tests;
