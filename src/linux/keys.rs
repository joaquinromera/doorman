//! What each key does in the picker, besides typing and Return.

use gtk::gdk::{Key, ModifierType};

/// The digits that open a row with Ctrl, from the first row down: in the
/// order of the keyboard, where 0 comes after 9.
const DIGITS: [u32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 0];

#[derive(Debug, PartialEq)]
pub enum Command {
    Up,
    Down,
    Cancel,
    /// Open the row at this position, counting from 0.
    Open(usize),
}

/// What `key` does. `code` says where it is on the keyboard, whatever it
/// types there.
pub fn command(key: Key, code: u32, modifiers: ModifierType) -> Option<Command> {
    match key {
        Key::Up => Some(Command::Up),
        Key::Down => Some(Command::Down),
        Key::Escape => Some(Command::Cancel),
        _ => shortcut(key, code, modifiers).map(Command::Open),
    }
}

/// The digit that opens the row at `position` with Ctrl, if one does.
pub fn digit(position: usize) -> Option<u32> {
    DIGITS.get(position).copied()
}

/// The position Ctrl and a digit stand for, without Alt or Super. On some
/// keyboards, such as French ones, the digits are typed with Shift: there the
/// digit opens its row, and so does its key by itself.
fn shortcut(key: Key, code: u32, modifiers: ModifierType) -> Option<usize> {
    let others = ModifierType::ALT_MASK | ModifierType::SUPER_MASK;
    if !modifiers.contains(ModifierType::CONTROL_MASK) || modifiers.intersects(others) {
        return None;
    }
    let shift = modifiers.contains(ModifierType::SHIFT_MASK);
    typed_digit(key).or_else(|| place_in_digit_row(code).filter(|_| !shift))
}

fn typed_digit(key: Key) -> Option<usize> {
    let typed = key.to_unicode()?.to_digit(10)?;
    DIGITS.iter().position(|&digit| digit == typed)
}

/// Where a key is in the row of digits, counting from 0. X11 numbers those
/// ten keys from 10 on whatever the layout, and GTK does the same on Wayland.
fn place_in_digit_row(code: u32) -> Option<usize> {
    let place = code.checked_sub(10)? as usize;
    (place < DIGITS.len()).then_some(place)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key outside the row of digits.
    const ELSEWHERE: u32 = 54;

    fn command(key: Key, modifiers: ModifierType) -> Option<Command> {
        super::command(key, ELSEWHERE, modifiers)
    }

    #[test]
    fn moves_with_the_arrows_and_cancels_with_escape() {
        let plain = ModifierType::empty();
        assert_eq!(command(Key::Up, plain), Some(Command::Up));
        assert_eq!(command(Key::Down, plain), Some(Command::Down));
        assert_eq!(command(Key::Escape, plain), Some(Command::Cancel));
    }

    #[test]
    fn opens_rows_with_control_and_a_digit() {
        let control = ModifierType::CONTROL_MASK;
        assert_eq!(command(Key::_3, control), Some(Command::Open(2)));
        assert_eq!(command(Key::_9, control), Some(Command::Open(8)));
        assert_eq!(command(Key::_0, control), Some(Command::Open(9)));
        assert_eq!(command(Key::KP_0, control), Some(Command::Open(9)));
        assert_eq!(command(Key::c, control), None);
        assert_eq!(command(Key::_3, ModifierType::empty()), None);
    }

    #[test]
    fn opens_rows_on_a_keyboard_whose_digits_need_shift() {
        let control = ModifierType::CONTROL_MASK;
        let shifted = control | ModifierType::SHIFT_MASK;
        // French: the first key types & and, with Shift, 1; the last à and 0.
        for (code, plain, digit, row) in [
            (10, Key::ampersand, Key::_1, 0),
            (19, Key::agrave, Key::_0, 9),
        ] {
            let opens = Some(Command::Open(row));
            assert_eq!(super::command(plain, code, control), opens);
            assert_eq!(super::command(digit, code, shifted), opens);
            assert_eq!(super::command(plain, code, ModifierType::empty()), None);
        }
        // The keys on either side of the row.
        assert_eq!(super::command(Key::Tab, 9, control), None);
        assert_eq!(super::command(Key::parenright, 20, control), None);
    }

    #[test]
    fn leaves_control_shift_and_a_digits_key_alone_where_digits_need_no_shift() {
        let shifted = ModifierType::CONTROL_MASK | ModifierType::SHIFT_MASK;
        assert_eq!(super::command(Key::numbersign, 12, shifted), None);
    }

    #[test]
    fn the_first_ten_rows_have_a_digit_the_tenth_0() {
        let digits: Vec<_> = (0..12).map_while(digit).collect();
        assert_eq!(digits, [1, 2, 3, 4, 5, 6, 7, 8, 9, 0]);
    }

    #[test]
    fn opens_no_row_when_alt_or_super_is_held_with_control() {
        // Ctrl+Alt+digit and Super+digit belong to the desktop on many.
        let control = ModifierType::CONTROL_MASK;
        for other in [ModifierType::ALT_MASK, ModifierType::SUPER_MASK] {
            assert_eq!(
                super::command(Key::_3, 12, control | other),
                None,
                "{other:?}"
            );
        }
    }
}
