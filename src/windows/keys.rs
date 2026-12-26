//! What each key does in the picker, besides typing.

use doorman::row_digits;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, MAPVK_VK_TO_CHAR, MapVirtualKeyW, VIRTUAL_KEY, VK_0, VK_9, VK_CONTROL, VK_DOWN,
    VK_ESCAPE, VK_MENU, VK_NUMPAD0, VK_NUMPAD9, VK_RETURN, VK_SHIFT, VK_UP,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Up,
    Down,
    /// Open the highlighted row.
    Open,
    /// Open the row at this position, counting from 0.
    OpenAt(usize),
    Cancel,
}

/// The keys held down with another.
#[derive(Clone, Copy, Default)]
pub struct Held {
    pub control: bool,
    pub shift: bool,
    pub alt: bool,
}

impl Held {
    /// Those held as the message being handled was sent.
    pub fn now() -> Self {
        // SAFETY: takes any key. Negative stands for down.
        let is_down = |key: VIRTUAL_KEY| unsafe { GetKeyState(key.into()) } < 0;
        Self {
            control: is_down(VK_CONTROL),
            shift: is_down(VK_SHIFT),
            alt: is_down(VK_MENU),
        }
    }
}

/// What `key` does with the others `held`.
pub fn command(key: VIRTUAL_KEY, held: Held) -> Option<Command> {
    match key {
        VK_UP => Some(Command::Up),
        VK_DOWN => Some(Command::Down),
        VK_RETURN => Some(Command::Open),
        VK_ESCAPE => Some(Command::Cancel),
        _ => shortcut(key, held, needs_shift(key)).map(Command::OpenAt),
    }
}

/// The position Ctrl and a digit stand for, without Alt. On some keyboards,
/// such as French ones, the digits are typed with Shift: there the digit
/// opens its row, and so does its key by itself.
fn shortcut(key: VIRTUAL_KEY, held: Held, needs_shift: bool) -> Option<usize> {
    if !held.control || held.alt || (held.shift && !needs_shift) {
        return None;
    }
    row_digits::position(digit(key)?)
}

/// The digit of `key`. Windows names the keys of the digits by them on all
/// keyboards, with and without Shift.
fn digit(key: VIRTUAL_KEY) -> Option<u32> {
    let first = match key {
        VK_0..=VK_9 => VK_0,
        VK_NUMPAD0..=VK_NUMPAD9 => VK_NUMPAD0,
        _ => return None,
    };
    Some((key - first).into())
}

/// Whether the keyboard types something else than a digit with `key` by
/// itself.
fn needs_shift(key: VIRTUAL_KEY) -> bool {
    // SAFETY: takes any key.
    let typed = unsafe { MapVirtualKeyW(key.into(), MAPVK_VK_TO_CHAR) };
    !char::from_u32(typed).is_some_and(|typed| typed.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONTROL: Held = Held {
        control: true,
        shift: false,
        alt: false,
    };

    #[test]
    fn moves_opens_and_cancels() {
        let plain = |key| command(key, Held::default());
        assert_eq!(plain(VK_UP), Some(Command::Up));
        assert_eq!(plain(VK_DOWN), Some(Command::Down));
        assert_eq!(plain(VK_RETURN), Some(Command::Open));
        assert_eq!(plain(VK_ESCAPE), Some(Command::Cancel));
        assert_eq!(plain(VK_0 + 3), None, "typed in the search");
    }

    #[test]
    fn opens_rows_with_control_and_a_digit() {
        let control = |key| command(key, CONTROL);
        assert_eq!(control(VK_0 + 3), Some(Command::OpenAt(2)));
        assert_eq!(control(VK_9), Some(Command::OpenAt(8)));
        assert_eq!(control(VK_0), Some(Command::OpenAt(9)));
        assert_eq!(control(VK_NUMPAD0 + 1), Some(Command::OpenAt(0)));
        assert_eq!(control(VK_NUMPAD0), Some(Command::OpenAt(9)));
        assert_eq!(control(b'C'.into()), None);
    }

    #[test]
    fn opens_no_row_when_alt_is_held_with_control() {
        // AltGr is the two of them, and types signs with digits on many.
        let held = Held {
            alt: true,
            ..CONTROL
        };
        assert_eq!(command(VK_0 + 3, held), None);
    }

    #[test]
    fn takes_shift_only_where_the_digits_need_it() {
        let held = Held {
            shift: true,
            ..CONTROL
        };
        assert_eq!(shortcut(VK_0 + 3, held, false), None);
        assert_eq!(shortcut(VK_0 + 3, held, true), Some(2));
        assert_eq!(shortcut(VK_0 + 3, CONTROL, true), Some(2));
    }

    #[test]
    fn knows_what_a_key_types_by_itself() {
        // The keypad types digits on every keyboard, and no letter is one.
        assert!(!needs_shift(VK_NUMPAD0 + 3));
        assert!(needs_shift(b'C'.into()));
    }
}
