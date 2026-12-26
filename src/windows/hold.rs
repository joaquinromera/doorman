//! The hold of a window on the pointer during a drag.

use windows_sys::Win32::{
    Foundation::HWND,
    UI::{
        Input::KeyboardAndMouse::{ReleaseCapture, SetCapture},
        WindowsAndMessaging::{KillTimer, SetTimer},
    },
};

const TIMER: usize = 1;
/// In milliseconds. Each tick moves a row held past the others by one.
const TICK: u32 = 100;

/// Until dropped, the window hears of the pointer wherever it is, and gets a
/// tick now and then, also while the pointer rests.
pub struct Hold(HWND);

impl Hold {
    /// Take hold of the pointer for `window`, of this thread.
    pub fn of(window: HWND) -> Self {
        // SAFETY: takes a window and numbers.
        unsafe {
            SetCapture(window);
            SetTimer(window, TIMER, TICK, None);
        }
        Self(window)
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        // SAFETY: takes any window, also one that is gone.
        unsafe {
            KillTimer(self.0, TIMER);
            ReleaseCapture();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows::{mailbox::Mailbox, testing::one_at_a_time};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetCapture;

    #[test]
    fn holds_the_pointer_until_dropped() {
        let _alone = one_at_a_time();
        let mailbox = Mailbox::open("DoormanTestHold");
        // SAFETY: takes nothing.
        let holder = || unsafe { GetCapture() };
        let hold = Hold::of(mailbox.window());
        assert_eq!(holder(), mailbox.window());
        drop(hold);
        assert!(holder().is_null());
        // SAFETY: takes any window. It says whether there was a timer.
        let ticking = unsafe { KillTimer(mailbox.window(), TIMER) };
        assert_eq!(ticking, 0);
    }
}
