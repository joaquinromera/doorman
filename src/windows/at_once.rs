//! Painting a window without flicker.

use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{
        BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
        EndPaint, HDC, PAINTSTRUCT, SRCCOPY, SelectObject,
    },
    UI::WindowsAndMessaging::GetClientRect,
};

/// Draw what is due of `window` with `draw`, away from the screen first and
/// then all at once.
pub fn paint(window: HWND, draw: impl Fn(HDC, &RECT)) {
    let (mut due, mut area) = (PAINTSTRUCT::default(), RECT::default());
    // SAFETY: what is made here is freed here, and nothing else draws on it.
    unsafe {
        let screen = BeginPaint(window, &mut due);
        GetClientRect(window, &mut area);
        let aside = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, area.right, area.bottom);
        let before = SelectObject(aside, bitmap);
        draw(aside, &area);
        BitBlt(screen, 0, 0, area.right, area.bottom, aside, 0, 0, SRCCOPY);
        SelectObject(aside, before);
        DeleteObject(bitmap);
        DeleteDC(aside);
        EndPaint(window, &due);
    }
}
