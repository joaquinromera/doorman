//! Opening things as the desktop does.

use super::wide;
use std::io;
use windows_sys::Win32::UI::{
    Shell::{SEE_MASK_FLAG_NO_UI, SHELLEXECUTEINFOW, ShellExecuteExW},
    WindowsAndMessaging::SW_SHOWNORMAL,
};

/// Open `what`, a link or a file, with whatever opens it.
pub fn open(what: &str) -> io::Result<()> {
    let what = wide(what);
    let mut order = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI,
        lpFile: what.as_ptr(),
        ..Default::default()
    };
    // Not above, where mutation testing would leave it out: what the tests
    // open has no window to show.
    order.nShow = SW_SHOWNORMAL;
    // SAFETY: `what` ends in a zero, and both outlive the call.
    match unsafe { ShellExecuteExW(&mut order) } {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::{super::testing::in_time, *};

    #[test]
    fn opens_what_is_there_and_says_when_it_is_not() {
        // Ends at once, and shows nothing.
        open("dllhost.exe").unwrap();
        // With a box about it, this would wait for someone to dismiss that.
        assert!(in_time(|| open(r"C:\nonexistent\page.html")).is_err());
    }
}
