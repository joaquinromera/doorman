use super::{
    super::testing::{Canvas, photo_file},
    *,
};
use std::fs;

const AREA: RECT = RECT {
    left: 10,
    top: 4,
    right: 46,
    bottom: 40,
};
/// The canvas starts out black.
const NOTHING: u32 = 0;

#[test]
fn fills_a_circle_smooth_at_the_edge_and_nothing_around_it() {
    let canvas = Canvas::new(56, 44);
    fill(canvas.dc, &AREA, 0xFF11_2233);
    // Windows writes colors with blue first.
    assert_eq!(canvas.color(28, 22), 0x0033_2211);
    let corners = [(10, 4), (45, 4), (10, 39), (45, 39)];
    assert_eq!(corners.map(|(x, y)| canvas.color(x, y)), [NOTHING; 4]);
    let beyond = [(9, 22), (46, 22), (28, 3), (28, 40)];
    assert_eq!(beyond.map(|(x, y)| canvas.color(x, y)), [NOTHING; 4]);
    let edges = [(10, 22), (45, 22), (28, 4), (28, 39)];
    assert!(edges.iter().all(|&(x, y)| canvas.color(x, y) != NOTHING));
    assert!(canvas.colors(AREA).len() > 4, "its edge is jagged");
}

#[test]
fn fills_a_circle_with_the_whole_photo_wherever_it_is() {
    // Red above blue, bigger than the circle.
    let file = photo_file("circle", &[0x00FF_0000, 0x0000_00FF]);
    let photo = Photo::open(file.to_str().unwrap(), 36).unwrap();
    let canvas = Canvas::new(56, 100);
    let lower = RECT {
        top: 54,
        bottom: 90,
        ..AREA
    };
    for area in [AREA, lower] {
        photo.fill(canvas.dc, &area);
        assert_eq!(canvas.color(28, area.top + 4), 0x0000_00FF, "red");
        assert_eq!(canvas.color(28, area.bottom - 5), 0x00FF_0000, "blue");
        assert_eq!(canvas.color(area.left, area.top), NOTHING);
    }
    fs::remove_file(file).expect("still open");
}

#[test]
fn opens_no_photo_that_is_missing_or_none() {
    assert!(Photo::open(r"C:\no\such\photo.png", 36).is_none());
    let file = photo_file("none", &[]);
    fs::write(&file, "no picture").unwrap();
    assert!(Photo::open(file.to_str().unwrap(), 36).is_none());
    fs::remove_file(file).unwrap();
}
