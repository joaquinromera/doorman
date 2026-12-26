//! Being the one Doorman that takes the links, of those started.

use super::wide;
use std::{ptr::null, time::Duration};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE, WAIT_TIMEOUT},
    System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject},
};

/// A turn at being the first, had from when `is_mine` says so until dropped.
/// Windows ends it with the program, however that ends.
pub struct Turn(HANDLE);

impl Turn {
    /// The turn that goes by `name` for the user logged on.
    pub fn at(name: &str) -> Self {
        let name = wide(&format!("Local\\{name}"));
        // SAFETY: `name` ends in a zero and outlives the call.
        Self(unsafe { CreateMutexW(null(), 0, name.as_ptr()) })
    }

    /// Whether this thread has it, waiting up to `patience` for that. Also
    /// when Windows gives no turns, as when the first runs as administrator:
    /// waiting would not help.
    pub fn is_mine(&self, patience: Duration) -> bool {
        // SAFETY: takes any handle.
        unsafe { WaitForSingleObject(self.0, patience.as_millis() as u32) != WAIT_TIMEOUT }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        // SAFETY: made in `at`. Releasing one that is not ours does nothing.
        unsafe {
            ReleaseMutex(self.0);
            CloseHandle(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    const SOON: Duration = Duration::from_millis(1);

    /// Whether another program could have the turn; a thread stands for it.
    fn is_free(name: &'static str) -> bool {
        let other = thread::spawn(|| Turn::at(name).is_mine(SOON));
        other.join().unwrap()
    }

    #[test]
    fn one_has_the_turn_until_it_is_done() {
        let name = "DoormanTestTurn";
        let turn = Turn::at(name);
        assert!(is_free(name), "had before it was asked for");
        assert!(turn.is_mine(SOON));
        assert!(!is_free(name));
        assert!(is_free("DoormanTestOtherTurn"));
        drop(turn);
        assert!(is_free(name));
    }

    #[test]
    fn does_not_wait_when_windows_gives_no_turns() {
        // No name may have a second backslash.
        assert!(Turn::at("no\\turn").is_mine(Duration::from_secs(60)));
    }
}
