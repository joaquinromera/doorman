//! Which digit opens which row with ⌘.

/// The digits that open a row, from the first row down: in the order of the
/// keyboard, where 0 comes after 9.
const DIGITS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];

/// The digit that opens the row at `position`, counting from 0, if one does.
pub fn digit(position: usize) -> Option<&'static str> {
    DIGITS.get(position).copied()
}

/// The position of the row that `key` opens, with ⌘ and no other modifier
/// held.
pub fn position(command_only: bool, key: &str) -> Option<usize> {
    let position = DIGITS.iter().position(|&digit| digit == key);
    position.filter(|_| command_only)
}

#[cfg(test)]
mod tests {
    use super::{digit, position};

    #[test]
    fn reads_command_and_a_digit_and_0_for_the_tenth_row() {
        assert_eq!(position(true, "1"), Some(0));
        assert_eq!(position(true, "3"), Some(2));
        assert_eq!(position(true, "9"), Some(8));
        assert_eq!(position(true, "0"), Some(9));
        assert_eq!(position(true, "10"), None);
        assert_eq!(position(true, "c"), None);
        assert_eq!(position(true, ""), None);
        assert_eq!(position(false, "3"), None);
    }

    #[test]
    fn the_first_ten_rows_have_a_digit_the_tenth_0() {
        let digits: Vec<_> = (0..12).map_while(digit).collect();
        assert_eq!(digits, ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"]);
    }
}
