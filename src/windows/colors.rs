//! The colors of the picker: light or dark, as Windows is set for apps, or
//! those of a contrast theme.

use super::registry::Registry;
use windows_sys::Win32::{
    Foundation::COLORREF,
    Graphics::Gdi::{
        COLOR_3DLIGHT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW,
        COLOR_WINDOWTEXT, DC_BRUSH, GetStockObject, GetSysColor, HBRUSH, HDC, SYS_COLOR_INDEX,
        SetDCBrushColor,
    },
    UI::{
        Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
        WindowsAndMessaging::{SPI_GETHIGHCONTRAST, SystemParametersInfoW},
    },
};

/// Where Windows keeps what is chosen in Settings, below Personalization.
const PERSONAL: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub background: COLORREF,
    pub text: COLORREF,
    /// Of what matters less than the text.
    pub faint: COLORREF,
    pub line: COLORREF,
    pub highlight: COLORREF,
    /// Of any text on the highlight.
    pub highlighted: COLORREF,
    /// Whether these are ours for dark apps. A contrast theme can be as dark.
    pub is_dark: bool,
}

impl Colors {
    /// Those to use now, going by the settings in `registry`.
    pub fn as_set(registry: &Registry) -> Self {
        Self::with_contrast(contrast_flags(), registry)
    }

    /// A contrast theme sets colors of its own, which go before dark ones.
    fn with_contrast(flags: u32, registry: &Registry) -> Self {
        let contrast = flags & HCF_HIGHCONTRASTON != 0;
        let dark = registry.number(PERSONAL, "AppsUseLightTheme") == Some(0);
        if dark && !contrast {
            Self::dark()
        } else {
            Self::of_the_system()
        }
    }

    /// Light, unless a contrast theme is on: Windows does not make these dark
    /// with the apps.
    pub fn of_the_system() -> Self {
        Self {
            background: system(COLOR_WINDOW),
            text: system(COLOR_WINDOWTEXT),
            faint: system(COLOR_GRAYTEXT),
            line: system(COLOR_3DLIGHT),
            highlight: system(COLOR_HIGHLIGHT),
            highlighted: system(COLOR_HIGHLIGHTTEXT),
            is_dark: false,
        }
    }

    /// Greys as in the dark apps of Windows, all the same in either order of
    /// red and blue.
    pub fn dark() -> Self {
        Self {
            background: 0x20_2020,
            text: 0xFF_FFFF,
            faint: 0xA0_A0A0,
            line: 0x3D_3D3D,
            is_dark: true,
            ..Self::of_the_system()
        }
    }
}

/// What fills with `color` on `canvas`, until it is asked for another. It
/// belongs to Windows and is not to be freed.
pub fn brush(canvas: HDC, color: COLORREF) -> HBRUSH {
    // SAFETY: `canvas` is being drawn on.
    unsafe {
        SetDCBrushColor(canvas, color);
        GetStockObject(DC_BRUSH)
    }
}

fn system(color: SYS_COLOR_INDEX) -> COLORREF {
    // SAFETY: takes any index.
    unsafe { GetSysColor(color) }
}

/// What Windows says about contrast themes, one of which may be on.
fn contrast_flags() -> u32 {
    let size = size_of::<HIGHCONTRASTW>() as u32;
    let mut contrast = HIGHCONTRASTW {
        cbSize: size,
        ..Default::default()
    };
    // SAFETY: `contrast` is of the size given.
    unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, size, (&raw mut contrast).cast(), 0) };
    contrast.dwFlags
}

#[cfg(test)]
mod tests {
    use super::{super::testing::ScratchRegistry, *};

    /// What Windows says of contrast themes while none is on.
    const NONE_ON: u32 = 126;

    #[test]
    fn goes_dark_only_when_apps_are_set_to() {
        let registry = ScratchRegistry::new("goes-dark");
        let colors = || Colors::with_contrast(NONE_ON, &registry);
        assert_eq!(colors(), Colors::of_the_system(), "not set");
        registry.set_number(PERSONAL, "AppsUseLightTheme", 0);
        assert_eq!(colors(), Colors::dark());
        registry.set_number(PERSONAL, "AppsUseLightTheme", 1);
        assert_eq!(colors(), Colors::of_the_system());
    }

    #[test]
    fn keeps_to_a_contrast_theme_also_when_apps_are_dark() {
        let registry = ScratchRegistry::new("keeps-to-contrast");
        registry.set_number(PERSONAL, "AppsUseLightTheme", 0);
        let colors = Colors::with_contrast(NONE_ON | HCF_HIGHCONTRASTON, &registry);
        assert_eq!(colors, Colors::of_the_system());
        let now = Colors::with_contrast(contrast_flags(), &registry);
        assert_eq!(Colors::as_set(&registry), now);
    }

    #[test]
    fn asks_windows_about_contrast_themes() {
        // The same setting where Windows keeps it.
        let kept =
            Registry::of_this_user().get(r"Control Panel\Accessibility\HighContrast", "Flags");
        assert_eq!(Some(contrast_flags().to_string()), kept);
    }

    /// How much two greys differ, from 1 to 21, as the accessibility
    /// guidelines for the web count it.
    fn contrast(one: COLORREF, other: COLORREF) -> f64 {
        let light = |grey: COLORREF| {
            let part = f64::from(grey & 0xFF) / 255.0;
            ((part + 0.055) / 1.055).powf(2.4) + 0.05
        };
        let (one, other) = (light(one), light(other));
        one.max(other) / one.min(other)
    }

    #[test]
    fn has_dark_colors_that_can_be_read() {
        let dark = Colors::dark();
        assert!(contrast(dark.text, dark.background) > 7.0);
        assert!(contrast(dark.faint, dark.background) > 4.5);
        let line = contrast(dark.line, dark.background);
        assert!((1.2..2.0).contains(&line), "{line}: unseen, or glaring");
    }
}
