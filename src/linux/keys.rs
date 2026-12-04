//! What each key does in the picker, besides typing and Return.

use gtk::gdk::{Key, ModifierType};

#[derive(Debug, PartialEq)]
pub enum Command {
    Up,
    Down,
    Cancel,
    /// Open the row at this position, counting from 0.
    Open(usize),
}

pub fn command(key: Key, modifiers: ModifierType) -> Option<Command> {
    match key {
        Key::Up => Some(Command::Up),
        Key::Down => Some(Command::Down),
        Key::Escape => Some(Command::Cancel),
        _ => shortcut(key, modifiers).map(Command::Open),
    }
}

/// The position Ctrl+1 to Ctrl+9 stand for, with no other modifier held.
fn shortcut(key: Key, modifiers: ModifierType) -> Option<usize> {
    let others = ModifierType::SHIFT_MASK | ModifierType::ALT_MASK | ModifierType::SUPER_MASK;
    let control_only =
        modifiers.contains(ModifierType::CONTROL_MASK) && !modifiers.intersects(others);
    let number = key.to_unicode()?.to_digit(10)? as usize;
    number.checked_sub(1).filter(|_| control_only)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_with_the_arrows_and_cancels_with_escape() {
        let plain = ModifierType::empty();
        assert_eq!(command(Key::Up, plain), Some(Command::Up));
        assert_eq!(command(Key::Down, plain), Some(Command::Down));
        assert_eq!(command(Key::Escape, plain), Some(Command::Cancel));
    }

    #[test]
    fn opens_rows_with_control_and_a_digit_from_one_to_nine() {
        let control = ModifierType::CONTROL_MASK;
        assert_eq!(command(Key::_3, control), Some(Command::Open(2)));
        assert_eq!(command(Key::_0, control), None);
        assert_eq!(command(Key::c, control), None);
        assert_eq!(command(Key::_3, ModifierType::empty()), None);
        assert_eq!(command(Key::_3, control | ModifierType::SHIFT_MASK), None);
    }
}
