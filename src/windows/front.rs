//! Which program may come to the front, where the keyboard is.

use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND},
    System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    },
    UI::WindowsAndMessaging::{
        ASFW_ANY, AllowSetForegroundWindow, GetForegroundWindow, GetWindowThreadProcessId,
        LSFW_LOCK, LSFW_UNLOCK, LockSetForegroundWindow,
    },
};

/// Keep other programs from taking the front: the browser just given a link
/// would take the keyboard from the picker for the next. The user still goes
/// where they like.
pub fn keep() {
    // SAFETY: takes a constant. Refused when this program is not in front.
    unsafe { LockSetForegroundWindow(LSFW_LOCK) };
}

/// Let the browsers just given a link, or those they hand it to, come to the
/// front. One already open would stay behind otherwise.
pub fn give() {
    // SAFETY: takes constants. Refused when this program may not come to the
    // front itself: then it is not Doorman's place to give.
    unsafe {
        LockSetForegroundWindow(LSFW_UNLOCK);
        AllowSetForegroundWindow(ASFW_ANY);
    }
}

/// The window in front.
pub fn window() -> HWND {
    // SAFETY: takes nothing.
    unsafe { GetForegroundWindow() }
}

/// The path of the program `window` belongs to, if Windows says.
pub fn program_of(window: HWND) -> Option<String> {
    let (mut id, mut path) = (0, [0; 1024]);
    let mut length = path.len() as u32;
    // SAFETY: a number to write to, a path with its length, and what is
    // opened is closed. All take the nothing that a refusal gives.
    let known = unsafe {
        GetWindowThreadProcessId(window, &mut id);
        let program = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
        let (to, kind) = (path.as_mut_ptr(), PROCESS_NAME_WIN32);
        let known = QueryFullProcessImageNameW(program, kind, to, &mut length);
        CloseHandle(program);
        known != 0
    };
    known.then(|| String::from_utf16_lossy(&path[..length as usize]))
}

#[cfg(test)]
mod tests {
    use super::{
        super::{mailbox::Mailbox, testing::wait_for},
        *,
    };
    use std::ptr::null_mut;

    #[test]
    fn knows_which_window_is_in_front() {
        // None is, for a moment, while one takes the place of another.
        let any = wait_for(|| (!window().is_null()).then_some(()));
        assert!(any.is_some());
    }

    #[test]
    fn knows_the_program_of_a_window() {
        let mailbox = Mailbox::open("DoormanTestProgram");
        let this = std::env::current_exe().unwrap();
        let program = program_of(mailbox.window()).unwrap();
        assert!(program.eq_ignore_ascii_case(this.to_str().unwrap()));
        assert_eq!(program_of(null_mut()), None);
    }
}
