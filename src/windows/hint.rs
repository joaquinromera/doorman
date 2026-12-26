//! What a text field says while empty, in a color of ours. Windows has one
//! grey for it, which cannot be read on a dark field.

use windows_sys::Win32::{
    Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::Gdi::{
        BeginPaint, DT_SINGLELINE, DrawTextW, EndPaint, FillRect, HBRUSH, PAINTSTRUCT,
        SelectObject, SetTextColor,
    },
    UI::{
        Shell::{DefSubclassProc, SetWindowSubclass},
        WindowsAndMessaging::{
            GetClientRect, GetParent, GetWindowTextLengthW, SendMessageW, WM_CTLCOLOREDIT,
            WM_GETFONT, WM_PAINT,
        },
    },
};

pub const HINT: &str = "Open with…";

/// Have `field` say it in `color` from now on, on what its window fills it
/// with.
pub fn color(field: HWND, color: COLORREF) {
    // SAFETY: a window of this same thread, and `told` lives forever.
    unsafe { SetWindowSubclass(field, Some(told), 0, color as usize) };
}

/// Called by Windows with each message for the field, ahead of the field.
unsafe extern "system" fn told(
    field: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    color: usize,
) -> LRESULT {
    // SAFETY: as Windows gave them.
    unsafe {
        if message == WM_PAINT && GetWindowTextLengthW(field) == 0 {
            paint(field, color as COLORREF);
            return 0;
        }
        DefSubclassProc(field, message, wparam, lparam)
    }
}

/// Paint all of `field`, which is empty.
fn paint(field: HWND, color: COLORREF) {
    let (mut due, mut area) = (PAINTSTRUCT::default(), RECT::default());
    let hint: Vec<u16> = HINT.encode_utf16().collect();
    // SAFETY: `hint` is as long as said, and the font and the brush belong to
    // others and are not freed here.
    unsafe {
        let canvas = BeginPaint(field, &mut due);
        GetClientRect(field, &mut area);
        let window = GetParent(field);
        let brush = SendMessageW(window, WM_CTLCOLOREDIT, canvas as WPARAM, field as LPARAM);
        FillRect(canvas, &area, brush as HBRUSH);
        SetTextColor(canvas, color);
        let font = SendMessageW(field, WM_GETFONT, 0, 0);
        let before = SelectObject(canvas, font as _);
        DrawTextW(
            canvas,
            hint.as_ptr(),
            hint.len() as i32,
            &mut area,
            DT_SINGLELINE,
        );
        SelectObject(canvas, before);
        EndPaint(field, &due);
    }
}
