//! The screen the picker goes on: the one with the pointer, where the link
//! was most likely clicked.

use std::mem::size_of;
use windows_sys::Win32::{
    Foundation::{POINT, RECT},
    Graphics::Gdi::{
        GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
    },
    UI::{
        HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
            SetProcessDpiAwarenessContext,
        },
        WindowsAndMessaging::GetCursorPos,
    },
};

pub struct Screen {
    /// What the taskbar leaves free.
    pub area: RECT,
    pub dpi: u32,
}

/// Have Windows leave the picker as drawn, not stretch it on a scaled
/// screen, which blurs it. For before the first window.
pub fn draw_at_its_own_scale() {
    // SAFETY: takes a constant. It fails when that was settled before, which
    // needs nothing done.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

pub fn with_pointer() -> Screen {
    let mut pointer = POINT::default();
    // SAFETY: a point to write to. Without a pointer it stays at the origin,
    // which is on the main screen.
    let screen = unsafe {
        GetCursorPos(&mut pointer);
        MonitorFromPoint(pointer, MONITOR_DEFAULTTONEAREST)
    };
    Screen {
        area: free_area(screen),
        dpi: dpi(screen),
    }
}

fn free_area(screen: HMONITOR) -> RECT {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` says its own size, which is how much gets written.
    unsafe { GetMonitorInfoW(screen, &mut info) };
    info.rcWork
}

fn dpi(screen: HMONITOR) -> u32 {
    // What stays if Windows does not say: a screen at 100%.
    let (mut across, mut down) = (96, 96);
    // SAFETY: two numbers to write to.
    unsafe { GetDpiForMonitor(screen, MDT_EFFECTIVE_DPI, &mut across, &mut down) };
    across
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_screen_with_room_and_a_scale() {
        draw_at_its_own_scale();
        let screen = with_pointer();
        let RECT {
            left,
            top,
            right,
            bottom,
        } = screen.area;
        assert!(right - left >= 640 && bottom - top >= 400);
        assert!((96..=480).contains(&screen.dpi));
    }
}
