//! The picture at the start of a row: the browser's icon, or for a profile
//! with a picture, that picture in a circle with the browser's icon smaller
//! on its corner.

use super::row::label;
use doorman::choice::{Choice, Picture};
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, rc::Retained};
use objc2_app_kit::{
    NSBox, NSBoxType, NSColor, NSFont, NSFontWeightSemibold, NSImage, NSImageScaling,
    NSImageSymbolConfiguration, NSImageView, NSTitlePosition, NSView, NSWorkspace,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use std::{cell::RefCell, collections::HashMap};

pub const SIZE: f64 = 36.0;
const BADGE: f64 = 18.0;

/// A SIZE-square view standing for `choice`.
pub fn choice_icon(choice: &Choice, mtm: MainThreadMarker) -> Retained<NSView> {
    let icon = NSView::initWithFrame(NSView::alloc(mtm), square(0.0, 0.0, SIZE));
    let browser = NSImageView::imageViewWithImage(&cached_icon(&choice.app), mtm);
    browser.setFrame(square(0.0, 0.0, SIZE));
    if let Some(picture) = &choice.picture {
        icon.addSubview(&profile_picture(picture, choice.title(), mtm));
        browser.setFrame(square(SIZE - BADGE + 3.0, -3.0, BADGE));
    }
    icon.addSubview(&browser);
    icon
}

/// The icon of the .app at `app`, loaded once though several rows show it.
fn cached_icon(app: &str) -> Retained<NSImage> {
    thread_local! {
        static ICONS: RefCell<HashMap<String, Retained<NSImage>>> = RefCell::default();
    }
    // Safari.app is a link into the system Cryptex: a link's icon gets an arrow.
    let real = std::fs::canonicalize(app).map_or(app.into(), |p| p.to_string_lossy().into_owned());
    let load = || NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(&real));
    ICONS.with_borrow_mut(|icons| icons.entry(app.into()).or_insert_with(load).clone())
}

fn profile_picture(picture: &Picture, name: &str, mtm: MainThreadMarker) -> Retained<NSView> {
    match picture {
        Picture::Photo(path) => photo(path, mtm).unwrap_or_else(|| initial(name, None, mtm)),
        Picture::Initial(color) => initial(name, *color, mtm),
        Picture::Symbol(symbol) => {
            symbol_circle(symbol, mtm).unwrap_or_else(|| initial(name, None, mtm))
        }
    }
}

fn photo(path: &str, mtm: MainThreadMarker) -> Option<Retained<NSView>> {
    let image = NSImage::initWithContentsOfFile(NSImage::alloc(), &NSString::from_str(path))?;
    let view = NSImageView::imageViewWithImage(&image, mtm);
    view.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
    view.setFrame(square(0.0, 0.0, SIZE));
    view.setWantsLayer(true);
    let layer = view.layer()?;
    layer.setCornerRadius(SIZE / 2.0);
    layer.setMasksToBounds(true);
    Some(Retained::into_super(Retained::into_super(view)))
}

/// The first letter of `name` on a circle of `color`, as Chrome draws it.
fn initial(name: &str, color: Option<u32>, mtm: MainThreadMarker) -> Retained<NSView> {
    let fill = color.unwrap_or(NEUTRAL);
    let letter = letter(name, text_color_on(fill), mtm);
    centered_on_circle(&letter, fill, mtm)
}

/// The SF Symbol named `symbol` in white on a grey circle, as Safari shows a
/// profile; None if this macOS has no such symbol.
fn symbol_circle(symbol: &str, mtm: MainThreadMarker) -> Option<Retained<NSView>> {
    let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str(symbol),
        None,
    )?;
    let weight = unsafe { NSFontWeightSemibold };
    let config = NSImageSymbolConfiguration::configurationWithPointSize_weight(15.0, weight);
    let image = image.imageWithSymbolConfiguration(&config)?;
    let view = NSImageView::imageViewWithImage(&image, mtm);
    view.setContentTintColor(Some(&NSColor::whiteColor()));
    view.setFrameSize(view.fittingSize());
    Some(centered_on_circle(&view, NEUTRAL, mtm))
}

fn centered_on_circle(content: &NSView, fill: u32, mtm: MainThreadMarker) -> Retained<NSView> {
    let circle = NSBox::new(mtm);
    circle.setBoxType(NSBoxType::Custom);
    circle.setTitlePosition(NSTitlePosition::NoTitle);
    circle.setBorderWidth(0.0);
    circle.setCornerRadius(SIZE / 2.0);
    // NSBox puts subviews in its content view, inset 5 points by default.
    circle.setContentViewMargins(NSSize::new(0.0, 0.0));
    circle.setFillColor(&srgb(fill));
    circle.setFrame(square(0.0, 0.0, SIZE));
    let size = content.frame().size;
    content.setFrameOrigin(NSPoint::new(
        (SIZE - size.width) / 2.0,
        (SIZE - size.height) / 2.0,
    ));
    circle.addSubview(content);
    Retained::into_super(circle)
}

/// Chrome's grey for profiles that never picked a color.
const NEUTRAL: u32 = 0xFF8E_8E93;

fn letter(name: &str, color: u32, mtm: MainThreadMarker) -> Retained<NSView> {
    let letter = label(&first_letter(name), 16.0, &srgb(color), mtm);
    letter.setFont(Some(&NSFont::systemFontOfSize_weight(16.0, unsafe {
        NSFontWeightSemibold
    })));
    letter.sizeToFit();
    Retained::into_super(Retained::into_super(letter))
}

fn first_letter(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default()
}

/// Black on light circles, white on dark ones.
fn text_color_on(argb: u32) -> u32 {
    let [_, r, g, b] = argb.to_be_bytes().map(f64::from);
    let light = 0.299 * r + 0.587 * g + 0.114 * b > 160.0;
    if light { 0xFF00_0000 } else { 0xFFFF_FFFF }
}

fn srgb(argb: u32) -> Retained<NSColor> {
    let [a, r, g, b] = argb.to_be_bytes().map(|c| f64::from(c) / 255.0);
    NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, a)
}

fn square(x: f64, y: f64, side: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(side, side))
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
