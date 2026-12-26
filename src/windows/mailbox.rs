//! Where the first Doorman gets the links the others were started with: a
//! window nobody sees.

use super::{arrival, wide};
use doorman::link::Link;
use std::{
    cell::RefCell,
    ptr::{null, null_mut},
    slice,
    sync::Once,
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    System::DataExchange::COPYDATASTRUCT,
    UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA,
        GetMessageW, GetWindowLongPtrW, HWND_MESSAGE, MSG, PostMessageW, RegisterClassW,
        SetWindowLongPtrW, WM_COPYDATA, WM_NULL, WNDCLASSW,
    },
};

/// The name of this kind of window, for the others to find it by.
pub const CLASS: &str = "DoormanMailbox";

/// Marks what is sent as a link, among all that programs can send a window.
pub const A_LINK: usize = 0x4C49_4E4B;

type Arrived = RefCell<Vec<Link>>;

pub struct Mailbox {
    /// Before `arrived`, to be gone before that is.
    window: Unseen,
    /// Those not taken yet. Boxed, to stay where the window looks for it.
    arrived: Box<Arrived>,
}

/// A window of this thread, there until dropped.
struct Unseen(HWND);

/// Ends the mailbox's wait, from any thread.
pub struct Waker(isize);

impl Mailbox {
    /// The mailbox that others find by `name`.
    pub fn open(name: &str) -> Self {
        register_class();
        let (class, name) = (wide(CLASS), wide(name));
        let (none, arrived) = (null_mut(), Box::<Arrived>::default());
        // SAFETY: both texts end in a zero and outlive the call. `arrived`
        // stays in place until the window is gone.
        let window = unsafe {
            let (class, name) = (class.as_ptr(), name.as_ptr());
            let window = CreateWindowExW(
                0,
                class,
                name,
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                none,
                none,
                null(),
            );
            SetWindowLongPtrW(window, GWLP_USERDATA, &raw const *arrived as isize);
            window
        };
        assert!(!window.is_null(), "Windows made no mailbox");
        let window = Unseen(window);
        Self { window, arrived }
    }

    /// The links that arrived since the last time, first come first.
    pub fn take(&self) -> Vec<Link> {
        self.arrived.take()
    }

    /// Wait until there may be something to do: a link arrived, or a `Waker`
    /// was used. False when Windows wants the program to end.
    pub fn wait(&self) -> bool {
        let mut message = MSG::default();
        // SAFETY: a message to write to, for any window of this thread.
        unsafe {
            let goes_on = GetMessageW(&mut message, null_mut(), 0, 0) > 0;
            DispatchMessageW(&message);
            goes_on
        }
    }

    /// The window itself, for tests that need one.
    #[cfg(test)]
    pub fn window(&self) -> HWND {
        self.window.0
    }

    pub fn waker(&self) -> Waker {
        Waker(self.window.0 as isize)
    }

    /// Take no more links, and give those that arrived until now.
    pub fn close(self) -> Vec<Link> {
        drop(self.window);
        self.arrived.take()
    }
}

impl Drop for Unseen {
    fn drop(&mut self) {
        // SAFETY: made in `Mailbox::open`, by this same thread.
        unsafe { DestroyWindow(self.0) };
    }
}

impl Waker {
    pub fn wake(&self) {
        // SAFETY: a message that carries nothing. Nothing happens when the
        // window is gone.
        unsafe { PostMessageW(self.0 as HWND, WM_NULL, 0, 0) };
    }
}

fn register_class() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let name = wide(CLASS);
        let class = WNDCLASSW {
            lpfnWndProc: Some(told),
            lpszClassName: name.as_ptr(),
            ..Default::default()
        };
        // SAFETY: `name` ends in a zero and outlives the call.
        unsafe { RegisterClassW(&class) };
    });
}

/// Called by Windows with each message for a mailbox.
unsafe extern "system" fn told(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message != WM_COPYDATA {
        // SAFETY: as Windows gave them.
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    }
    // SAFETY: nothing yet, or what `open` set, there as long as the window.
    // Windows gives this message with data that is there during the call.
    let (arrived, sent) = unsafe {
        let arrived = GetWindowLongPtrW(window, GWLP_USERDATA) as *const Arrived;
        (arrived.as_ref(), (lparam as *const COPYDATASTRUCT).as_ref())
    };
    let (Some(arrived), Some(url)) = (arrived, sent.and_then(url_in)) else {
        return 0;
    };
    arrived.borrow_mut().extend(arrival::of(url));
    // What is sent, not posted, does not end the wait by itself.
    Waker(window as isize).wake();
    1
}

/// The URL in what a Doorman sent, or none if something else sent it.
fn url_in(sent: &COPYDATASTRUCT) -> Option<String> {
    if sent.dwData != A_LINK || sent.lpData.is_null() {
        return None;
    }
    // SAFETY: Windows copied that many bytes there.
    let bytes = unsafe { slice::from_raw_parts(sent.lpData.cast::<u8>(), sent.cbData as usize) };
    String::from_utf8(bytes.to_vec()).ok()
}

#[cfg(test)]
mod tests;
