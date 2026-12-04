//! The initial on a colored circle that stands for a profile without a
//! picture, as Chrome draws it.

/// Chrome's grey for profiles that never picked a color.
pub const NEUTRAL: u32 = 0xFF8E_8E93;

pub fn first_letter(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default()
}

/// Black on light circles, white on dark ones.
pub fn text_color_on(argb: u32) -> u32 {
    let [_, r, g, b] = argb.to_be_bytes().map(f64::from);
    let light = 0.299 * r + 0.587 * g + 0.114 * b > 160.0;
    if light { 0xFF00_0000 } else { 0xFFFF_FFFF }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_first_letter_in_capitals() {
        assert_eq!(first_letter("work"), "W");
        assert_eq!(first_letter("ébano"), "É");
        assert_eq!(first_letter(""), "");
    }

    #[test]
    fn writes_dark_on_light_circles_and_light_on_dark_ones() {
        assert_eq!(text_color_on(0xFFFF_F176), 0xFF00_0000);
        assert_eq!(text_color_on(0xFF1A_73E8), 0xFFFF_FFFF);
    }
}
