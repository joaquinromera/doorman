//! The bare window of a picker: no title bar, over the other windows, and
//! what it is told goes to the picker.

use super::{front, picker::Picker, wide};
use std::{
    ptr::{null, null_mut},
    sync::Once,
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::{
        Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute},
        Gdi::{
            BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
            EndPaint, HDC, InvalidateRect, PAINTSTRUCT, SRCCOPY, SelectObject,
        },
    },
    UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA,
        GetClientRect, GetMessageW, GetWindowLongPtrW, IDC_ARROW, LoadCursorW, MSG, PostMessageW,
        RegisterClassW, SET_WINDOW_POS_FLAGS, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW,
        SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, WM_APP, WM_NULL, WNDCLASSW,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    },
};

/// The name of this kind of window, also for tests to find it by.
pub const CLASS: &str = "DoormanPicker";

/// A message of our own: time to take the keyboard back.
pub const TAKE_KEYBOARD: u32 = WM_APP;

const SHOWN_WHERE_IT_IS: SET_WINDOW_POS_FLAGS =
    SWP_SHOWWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER;

pub struct Window(HWND);

impl Window {
    /// A window not shown yet, over `area` of the screen.
    pub fn new(area: &RECT) -> Self {
        register_class();
        let (class, title) = (wide(CLASS), wide("Doorman"));
        let (width, height) = (area.right - area.left, area.bottom - area.top);
        let (none, style) = (null_mut(), WS_EX_TOPMOST | WS_EX_TOOLWINDOW);
        // SAFETY: both texts end in a zero and outlive the call.
        let window = unsafe {
            CreateWindowExW(
                style,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                area.left,
                area.top,
                width,
                height,
                none,
                none,
                none,
                null(),
            )
        };
        assert!(!window.is_null(), "Windows made no window");
        round_corners(window);
        Self(window)
    }

    /// Show the window with the keyboard, over the one `before` it, and hand
    /// `picker` what it is told until `is_over`.
    pub fn run(&self, picker: &Picker, before: Option<Self>, is_over: impl Fn() -> bool) {
        // SAFETY: the window is this thread's own, and `picker` outlives its
        // use: it is taken back below, before this returns.
        unsafe {
            SetWindowLongPtrW(self.0, GWLP_USERDATA, picker as *const Picker as isize);
            // Not with ShowWindow: its first call does as the program that
            // started Doorman asks, which can be to stay hidden.
            SetWindowPos(self.0, null_mut(), 0, 0, 0, 0, SHOWN_WHERE_IT_IS);
            self.take_keyboard();
            drop(before);
            let mut message = MSG::default();
            while !is_over() && GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
                DispatchMessageW(&message);
            }
            SetWindowLongPtrW(self.0, GWLP_USERDATA, 0);
        }
    }

    /// Take the keyboard and keep it. Windows may refuse. The picker is then
    /// on top all the same, and a click gives it the keyboard.
    pub fn take_keyboard(&self) {
        // SAFETY: takes any window.
        unsafe { SetForegroundWindow(self.0) };
        front::keep();
    }

    /// Have the picker told `TAKE_KEYBOARD` once Windows is done with what it
    /// is telling now.
    pub fn take_keyboard_next(&self) {
        // SAFETY: a message that carries nothing.
        unsafe { PostMessageW(self.0, TAKE_KEYBOARD, 0, 0) };
    }

    /// Have `run` look again whether it is over. Some messages do not end
    /// its wait for the next one.
    pub fn wake(&self) {
        // SAFETY: a message that carries nothing.
        unsafe { PostMessageW(self.0, WM_NULL, 0, 0) };
    }

    /// Have all of it drawn again.
    pub fn redraw(&self) {
        // SAFETY: no area stands for all of it.
        unsafe { InvalidateRect(self.0, null(), 0) };
    }

    /// Draw what is due with `draw`, away from the screen first, so that
    /// nothing flickers.
    pub fn paint(&self, draw: impl Fn(HDC, &RECT)) {
        let (mut due, mut area) = (PAINTSTRUCT::default(), RECT::default());
        // SAFETY: what is made here is freed here, and nothing else draws on
        // it.
        unsafe {
            let screen = BeginPaint(self.0, &mut due);
            GetClientRect(self.0, &mut area);
            let aside = CreateCompatibleDC(screen);
            let bitmap = CreateCompatibleBitmap(screen, area.right, area.bottom);
            let before = SelectObject(aside, bitmap);
            draw(aside, &area);
            BitBlt(screen, 0, 0, area.right, area.bottom, aside, 0, 0, SRCCOPY);
            SelectObject(aside, before);
            DeleteObject(bitmap);
            DeleteDC(aside);
            EndPaint(self.0, &due);
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: made in `new`, by this same thread.
        unsafe { DestroyWindow(self.0) };
    }
}

fn register_class() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let name = wide(CLASS);
        // SAFETY: `name` ends in a zero and outlives the call.
        unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(told),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                lpszClassName: name.as_ptr(),
                ..Default::default()
            };
            RegisterClassW(&class);
        }
    });
}

/// As Windows 11 rounds other windows, which it does not do unasked for one
/// without a title bar. Windows 10 does not know of it, and is left square.
fn round_corners(window: HWND) {
    let (what, how) = (DWMWA_WINDOW_CORNER_PREFERENCE as u32, DWMWCP_ROUND);
    let size = size_of_val(&how) as u32;
    // SAFETY: `how` is of the size given.
    unsafe { DwmSetWindowAttribute(window, what, (&raw const how).cast(), size) };
}

/// Called by Windows with each message for a picker's window.
unsafe extern "system" fn told(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: nothing, or the picker `run` was given, while it still runs.
    let picker = unsafe { (GetWindowLongPtrW(window, GWLP_USERDATA) as *const Picker).as_ref() };
    let handled = picker.is_some_and(|picker| picker.handle(message, wparam, lparam));
    if handled {
        return 0;
    }
    // SAFETY: as Windows gave them.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}
