use super::{
    super::testing::{Canvas, choice, photo_file},
    *,
};
use std::fs;
use windows_sys::Win32::Graphics::Gdi::{SetBkMode, TRANSPARENT};

const AREA: RECT = RECT {
    left: 4,
    top: 4,
    right: 40,
    bottom: 40,
};

/// The row `title` with `picture`, drawn by `pictures`.
fn drawn_by(pictures: &Pictures, title: &str, picture: Option<Picture>) -> Canvas {
    let mut choice = choice(title, r"C:\Windows\explorer.exe");
    choice.picture = picture;
    let layout = Layout::new(96, 1);
    let canvas = Canvas::new(48, 48);
    let fonts = Fonts::new(&layout);
    // As the picker does, or a letter comes with a box around it.
    // SAFETY: takes a canvas of this thread.
    unsafe { SetBkMode(canvas.dc, TRANSPARENT as i32) };
    pictures.draw(canvas.dc, &choice, AREA, &layout, &fonts);
    canvas
}

fn drawn(title: &str, picture: Option<Picture>) -> Canvas {
    drawn_by(&Pictures::default(), title, picture)
}

fn pixels(canvas: &Canvas) -> Vec<u32> {
    canvas.pixels(canvas.area())
}

/// Past the circle, where only the browser's icon can be.
fn has_icon_on_the_corner(canvas: &Canvas) -> bool {
    let corner = RECT {
        left: 36,
        top: 36,
        right: 43,
        bottom: 43,
    };
    canvas.colors(corner).len() > 1
}

#[test]
fn draws_the_browser_alone_or_on_the_corner_of_the_profiles_picture() {
    let alone = drawn("Work", None);
    let icon = Canvas::new(48, 48);
    BrowserIcon::of(r"C:\Windows\explorer.exe", 36).draw(icon.dc, &AREA);
    assert!(pixels(&alone) == pixels(&icon));
    let initial = drawn("Work", Some(Picture::Initial(Some(0xFF11_2233))));
    assert!(has_icon_on_the_corner(&initial));
    assert_eq!(initial.color(10, 14), 0x0033_2211, "the circle");
}

const BLUE: u32 = 0xFF1A_73E8;
const YELLOW: u32 = 0xFFFF_F176;
/// Within the circle, and clear of the browser's icon.
const LETTER: RECT = RECT {
    left: 12,
    top: 8,
    right: 25,
    bottom: 36,
};

fn initial_on(color: u32, title: &str) -> Canvas {
    drawn(title, Some(Picture::Initial(Some(color))))
}

#[test]
fn writes_the_initial_light_on_a_dark_circle_and_dark_on_a_light_one() {
    let colors = |color| initial_on(color, "work").colors(LETTER);
    let (white, black) = (0x00FF_FFFF, 0);
    let [dark, light] = [BLUE, YELLOW].map(colors);
    assert!(dark.contains(&white) && !dark.contains(&black));
    assert!(light.contains(&black) && !light.contains(&white));
}

#[test]
fn writes_the_first_character_whole_and_only_that() {
    let written = |title| pixels(&initial_on(BLUE, title));
    assert!(written("work") == written("Wide"));
    assert!(written("work") != written("Home"));
    assert!(written("e\u{301}bano") != written("ebano"), "no accent");
    // Windows takes an & for a mark of its own, unless told not to.
    assert!(written("& Co") != written(" "));
}

#[test]
fn writes_the_initial_in_the_middle() {
    let canvas = initial_on(YELLOW, "H");
    let is_black = |&(x, y): &(i32, i32)| canvas.color(x, y) == 0;
    // Within the circle, as it is black around that too, and left of the
    // browser's icon; an H is as wide on the other side.
    let points = (12..33).flat_map(|y| (10..25).map(move |x| (x, y)));
    let letter: Vec<_> = points.filter(is_black).collect();
    let top = letter.iter().map(|point| point.1).min().unwrap();
    let bottom = letter.iter().map(|point| point.1).max().unwrap();
    let left = letter.iter().map(|point| point.0).min().unwrap();
    assert!(
        (21..=25).contains(&((top + bottom) / 2)),
        "{top} to {bottom}"
    );
    assert!((14..=18).contains(&left), "from {left}");
}

#[test]
fn draws_a_photo_or_the_initial_on_grey_when_it_cannot() {
    let file = photo_file("pictures", &[0x0000_FF00, 0x00FF_0000]);
    let photo = || Some(Picture::Photo(file.to_str().unwrap().into()));
    let pictures = Pictures::default();
    let striped = drawn_by(&pictures, "Work", photo());
    assert_eq!(striped.color(20, 8), 0x0000_FF00);
    assert_eq!(striped.color(12, 24), 0x0000_00FF, "the photo is too big");
    assert!(has_icon_on_the_corner(&striped));
    fs::remove_file(&file).unwrap();
    let again = drawn_by(&pictures, "Work", photo());
    assert!(pixels(&again) == pixels(&striped), "it was read again");
    let grey = pixels(&drawn("Work", Some(Picture::Initial(None))));
    assert!(pixels(&drawn("Work", photo())) == grey);
    let symbol = Picture::Symbol("person.fill".into());
    assert!(pixels(&drawn("Work", Some(symbol))) == grey);
}
