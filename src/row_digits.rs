//! The digit that opens each row, with Ctrl on Linux and Windows.

/// From the first row down, in the order of the keyboard, where 0 comes
/// after 9.
const DIGITS: [u32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 0];

/// The digit that opens the row at `position`, counting from 0, if one does.
pub fn digit(position: usize) -> Option<u32> {
    DIGITS.get(position).copied()
}

/// The position of the row that `digit` opens.
pub fn position(digit: u32) -> Option<usize> {
    DIGITS.iter().position(|&of_row| of_row == digit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_ten_rows_have_a_digit_the_tenth_0() {
        let digits: Vec<_> = (0..12).map_while(digit).collect();
        assert_eq!(digits, [1, 2, 3, 4, 5, 6, 7, 8, 9, 0]);
    }

    #[test]
    fn each_digit_opens_the_row_that_has_it() {
        assert_eq!([1, 9, 0].map(position), [Some(0), Some(8), Some(9)]);
        assert_eq!(position(10), None);
    }
}
