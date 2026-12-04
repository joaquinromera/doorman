//! The picture at the start of a row: the browser's icon, or for a profile
//! with a picture, that picture in a circle with the browser's icon smaller
//! on its corner.

use doorman::{
    choice::{Choice, Picture},
    initial::{NEUTRAL, first_letter, text_color_on},
};
use gtk::{cairo, gdk, prelude::*};
use std::{f64::consts::TAU, path::Path};

const SIZE: i32 = 36;
const BADGE: i32 = 18;

/// A SIZE-square widget standing for `choice`.
pub fn choice_icon(choice: &Choice) -> gtk::Widget {
    let browser = browser_icon(&choice.app);
    let Some(picture) = &choice.picture else {
        browser.set_pixel_size(SIZE);
        return browser.upcast();
    };
    browser.set_pixel_size(BADGE);
    browser.set_halign(gtk::Align::End);
    browser.set_valign(gtk::Align::End);
    let icon = gtk::Overlay::new();
    icon.set_child(Some(&profile_picture(picture, choice.title())));
    icon.add_overlay(&browser);
    icon.set_valign(gtk::Align::Center);
    icon.upcast()
}

/// The icon of the browser at `executable`, or a generic one when the icon
/// theme has none by its name, as happens with some Snaps.
fn browser_icon(executable: &str) -> gtk::Image {
    let image = gtk::Image::new();
    let theme = gtk::IconTheme::for_display(&image.display());
    image.set_icon_name(Some(&themed_or_generic(&theme, icon_name(executable))));
    image
}

fn themed_or_generic(theme: &gtk::IconTheme, name: String) -> String {
    if theme.has_icon(&name) {
        name
    } else {
        "web-browser".into()
    }
}

/// The themed icon of the browser at `executable`: packages name the icon
/// after it, less the release channel.
fn icon_name(executable: &str) -> String {
    let file = Path::new(executable).file_name().unwrap_or_default();
    file.to_string_lossy().trim_end_matches("-stable").into()
}

fn profile_picture(picture: &Picture, name: &str) -> gtk::Widget {
    match picture {
        Picture::Photo(path) => photo(path).unwrap_or_else(|| initial(name, NEUTRAL)),
        Picture::Initial(color) => initial(name, color.unwrap_or(NEUTRAL)),
        // Only Safari, which Linux lacks, has symbols.
        Picture::Symbol(_) => initial(name, NEUTRAL),
    }
}

fn photo(path: &str) -> Option<gtk::Widget> {
    let texture = gdk::Texture::from_filename(path).ok()?;
    let photo = gtk::Image::from_paintable(Some(&texture));
    photo.set_pixel_size(SIZE);
    photo.add_css_class("photo");
    photo.set_overflow(gtk::Overflow::Hidden);
    Some(photo.upcast())
}

/// The first letter of `name` on a circle of `color`, as Chrome draws it.
fn initial(name: &str, color: u32) -> gtk::Widget {
    let letter = gtk::Label::new(Some(&first_letter(name)));
    letter.add_css_class("initial");
    // GTK styles colors by class, so only black or white can be picked here.
    let dark = text_color_on(color) == 0xFF00_0000;
    letter.add_css_class(if dark { "on-light" } else { "on-dark" });
    let icon = gtk::Overlay::new();
    icon.set_child(Some(&circle(color)));
    icon.add_overlay(&letter);
    icon.upcast()
}

fn circle(argb: u32) -> gtk::DrawingArea {
    let circle = gtk::DrawingArea::new();
    circle.set_content_width(SIZE);
    circle.set_content_height(SIZE);
    circle.set_draw_func(move |_, canvas, _, _| fill_circle(canvas, argb));
    circle
}

fn fill_circle(canvas: &cairo::Context, argb: u32) {
    let [a, r, g, b] = argb.to_be_bytes().map(|c| f64::from(c) / 255.0);
    canvas.set_source_rgba(r, g, b, a);
    let radius = f64::from(SIZE) / 2.0;
    canvas.arc(radius, radius, radius, 0.0, TAU);
    // A failed fill leaves the circle empty, with nothing to recover.
    let _ = canvas.fill();
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::linux::testing::{choice, png};

    #[gtk::test]
    fn stands_a_browser_alone_or_behind_the_profile_picture() {
        assert!(choice_icon(&choice("Work", None)).is::<gtk::Image>());
        let initial = choice("Work", Some(Picture::Initial(None)));
        assert!(choice_icon(&initial).is::<gtk::Overlay>());
    }

    #[gtk::test]
    fn draws_a_photo_and_falls_back_to_the_initial_without_one() {
        let path = png("avatar-photo");
        let photo = Picture::Photo(path.to_string_lossy().into());
        assert!(profile_picture(&photo, "Work").is::<gtk::Image>());
        std::fs::remove_file(path).unwrap();
        assert!(profile_picture(&photo, "Work").is::<gtk::Overlay>());
        let symbol = Picture::Symbol("person.fill".into());
        assert!(profile_picture(&symbol, "Work").is::<gtk::Overlay>());
    }

    #[test]
    fn fills_the_circle_with_the_color() {
        let mut surface = cairo::ImageSurface::create(cairo::Format::ARgb32, SIZE, SIZE).unwrap();
        fill_circle(&cairo::Context::new(&surface).unwrap(), 0xFF11_2233);
        let stride = surface.stride() as usize;
        let data = surface.data().unwrap();
        let pixel = |x: usize, y: usize| {
            let at = y * stride + x * 4;
            u32::from_ne_bytes(data[at..at + 4].try_into().unwrap())
        };
        assert_eq!((pixel(18, 18), pixel(0, 0)), (0xFF11_2233, 0));
    }

    #[gtk::test]
    fn shows_a_generic_browser_icon_when_the_theme_lacks_the_browsers_own() {
        let icon = png("themed");
        let name = icon.file_stem().unwrap().to_string_lossy().into_owned();
        let theme = gtk::IconTheme::new();
        theme.set_search_path(&[icon.parent().unwrap()]);
        assert_eq!(themed_or_generic(&theme, name.clone()), name);
        let missing = themed_or_generic(&theme, "no-such-browser".into());
        assert_eq!(missing, "web-browser");
        std::fs::remove_file(icon).unwrap();
    }

    #[test]
    fn names_the_icon_after_the_executable_without_its_channel() {
        assert_eq!(icon_name("/usr/bin/google-chrome-stable"), "google-chrome");
        assert_eq!(icon_name("/usr/bin/brave-browser"), "brave-browser");
    }
}
