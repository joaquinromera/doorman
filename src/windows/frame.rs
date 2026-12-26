//! The edge that Windows itself draws around a window.

use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{
        DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
        DWMWINDOWATTRIBUTE, DwmSetWindowAttribute,
    },
};

/// As Windows 11 rounds other windows, which it does not do unasked for one
/// without a title bar. Windows 10 does not know of it, and is left square.
pub fn round_corners(window: HWND) {
    set(window, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND);
}

/// Draw the edge for a dark window.
pub fn darken(window: HWND) {
    set(window, DWMWA_USE_IMMERSIVE_DARK_MODE, 1);
}

fn set(window: HWND, what: DWMWINDOWATTRIBUTE, how: i32) {
    let size = size_of_val(&how) as u32;
    // SAFETY: `how` is of the size given.
    unsafe { DwmSetWindowAttribute(window, what as u32, (&raw const how).cast(), size) };
}

#[cfg(test)]
mod tests {
    use super::{
        super::{layout::Layout, testing::one_at_a_time, window::Window},
        *,
    };
    use windows_sys::Win32::{Foundation::RECT, Graphics::Dwm::DwmGetWindowAttribute};

    #[test]
    fn asks_for_a_dark_edge_only_when_told_to() {
        let _alone = one_at_a_time();
        let window = Window::new(&Layout::new(96, 1), &RECT::default());
        let is_dark = || {
            let (mut dark, what) = (0i32, DWMWA_USE_IMMERSIVE_DARK_MODE as u32);
            let place = (&raw mut dark).cast();
            // SAFETY: `dark` is of the size given.
            let known = unsafe { DwmGetWindowAttribute(window.handle(), what, place, 4) };
            assert_eq!(known, 0);
            dark != 0
        };
        assert!(!is_dark());
        darken(window.handle());
        assert!(is_dark());
    }
}
