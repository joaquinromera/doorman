//! Which digit opens which row with ⌘.

use objc2_app_kit::NSEventModifierFlags as Modifiers;

/// The digits that open a row, from the first row down: in the order of the
/// keyboard, where 0 comes after 9.
const DIGITS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];

/// The digit that opens the row at `position`, counting from 0, if one does.
pub fn digit(position: usize) -> Option<&'static str> {
    DIGITS.get(position).copied()
}

/// The codes of the keys those digits are on, whatever the keyboard's layout
/// has them type: kVK_ANSI_1 to kVK_ANSI_0 in HIToolbox's Events.h.
const KEYS: [u16; 10] = [18, 19, 20, 21, 23, 22, 26, 28, 25, 29];

/// The position of the row that a key press opens: ⌘ and a digit, without
/// Control or Option. On some keyboards, such as French ones, the digits are
/// typed with Shift: there the digit opens its row, and so does its key by
/// itself, which matters for 3 to 5: macOS takes ⌘⇧ and those for
/// screenshots. Caps Lock changes nothing, and neither does the mark on the keys of
/// the keypad.
pub fn position(typed: &str, code: u16, held: Modifiers) -> Option<usize> {
    let others = Modifiers::Control | Modifiers::Option;
    if !held.contains(Modifiers::Command) || held.intersects(others) {
        return None;
    }
    let shift = held.contains(Modifiers::Shift);
    let by_place = || KEYS.iter().position(|&key| key == code);
    let by_digit = DIGITS.iter().position(|&digit| digit == typed);
    by_digit.or_else(|| by_place().filter(|_| !shift))
}

#[cfg(test)]
mod tests {
    use super::{Modifiers, digit, position};

    const COMMAND: Modifiers = Modifiers::Command;
    /// A key outside the row of digits.
    const ELSEWHERE: u16 = 8;

    #[test]
    fn reads_command_and_a_digit_and_0_for_the_tenth_row() {
        let with_command = |typed| position(typed, ELSEWHERE, COMMAND);
        assert_eq!(with_command("1"), Some(0));
        assert_eq!(with_command("3"), Some(2));
        assert_eq!(with_command("9"), Some(8));
        assert_eq!(with_command("0"), Some(9));
        assert_eq!(with_command("10"), None);
        assert_eq!(with_command("c"), None);
        assert_eq!(with_command(""), None);
    }

    #[test]
    fn needs_command_without_control_or_option() {
        for held in [
            Modifiers::empty(),
            Modifiers::Shift,
            COMMAND | Modifiers::Control,
            COMMAND | Modifiers::Option,
        ] {
            assert_eq!(position("3", 20, held), None, "{held:?}");
        }
    }

    #[test]
    fn ignores_caps_lock_and_the_keypads_mark() {
        assert_eq!(position("3", 20, COMMAND | Modifiers::CapsLock), Some(2));
        assert_eq!(position("3", 85, COMMAND | Modifiers::NumericPad), Some(2));
    }

    #[test]
    fn reads_the_keys_of_a_keyboard_whose_digits_need_shift() {
        // French: the first key types & and, with Shift, 1; the last à and 0.
        for (plain, digit, code, row) in [("&", "1", 18, 0), ("à", "0", 29, 9)] {
            assert_eq!(position(plain, code, COMMAND), Some(row));
            assert_eq!(position(digit, code, COMMAND | Modifiers::Shift), Some(row));
        }
        // Where digits need no Shift, ⌘⇧3 is not ⌘3.
        assert_eq!(position("#", 20, COMMAND | Modifiers::Shift), None);
    }

    #[test]
    fn the_first_ten_rows_have_a_digit_the_tenth_0() {
        let digits: Vec<_> = (0..12).map_while(digit).collect();
        assert_eq!(digits, ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"]);
    }
}
