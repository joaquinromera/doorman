//! The icon of a browser, taken from its program.

use super::wide;
use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::RECT,
    Graphics::Gdi::HDC,
    UI::{
        Shell::{SHGSI_ICON, SHGetStockIconInfo, SHSTOCKICONINFO, SIID_WORLD},
        WindowsAndMessaging::{DI_NORMAL, DestroyIcon, DrawIconEx, HICON, PrivateExtractIconsW},
    },
};

pub struct BrowserIcon(HICON);

impl BrowserIcon {
    /// The icon of `program`, `side` pixels wide and tall, or a globe if it
    /// has none.
    pub fn of(program: &str, side: i32) -> Self {
        Self(first_icon_in(program, side).unwrap_or_else(globe))
    }

    /// Draw it as big as `area`.
    pub fn draw(&self, canvas: HDC, area: &RECT) {
        let (width, height) = (area.right - area.left, area.bottom - area.top);
        let (none, left, top) = (null_mut(), area.left, area.top);
        // SAFETY: the icon is there until dropped.
        unsafe { DrawIconEx(canvas, left, top, self.0, width, height, 0, none, DI_NORMAL) };
    }
}

impl Drop for BrowserIcon {
    fn drop(&mut self) {
        // SAFETY: both ways to get one leave it to us to free.
        unsafe { DestroyIcon(self.0) };
    }
}

fn first_icon_in(program: &str, side: i32) -> Option<HICON> {
    let (path, mut icon) = (wide(program), null_mut());
    // SAFETY: `path` ends in a zero, and there is room for the one asked for.
    unsafe { PrivateExtractIconsW(path.as_ptr(), 0, side, side, &mut icon, null_mut(), 1, 0) };
    (!icon.is_null()).then_some(icon)
}

fn globe() -> HICON {
    let mut about = SHSTOCKICONINFO {
        cbSize: size_of::<SHSTOCKICONINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `about` says how big it is.
    unsafe { SHGetStockIconInfo(SIID_WORLD, SHGSI_ICON, &mut about) };
    about.hIcon
}

#[cfg(test)]
mod tests;
