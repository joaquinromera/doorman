//! The edge that Windows itself draws around a window.

use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute},
};

/// As Windows 11 rounds other windows, which it does not do unasked for one
/// without a title bar. Windows 10 does not know of it, and is left square.
pub fn round_corners(window: HWND) {
    let (what, how) = (DWMWA_WINDOW_CORNER_PREFERENCE as u32, DWMWCP_ROUND);
    let size = size_of_val(&how) as u32;
    // SAFETY: `how` is of the size given.
    unsafe { DwmSetWindowAttribute(window, what, (&raw const how).cast(), size) };
}
