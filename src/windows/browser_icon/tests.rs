use super::{
    super::testing::{Canvas, one_at_a_time},
    *,
};
use windows_sys::Win32::{
    Foundation::GetLastError,
    UI::WindowsAndMessaging::{GetIconInfo, ICONINFO},
};

/// Windows' own, on every Windows, and with an icon.
const EXPLORER: &str = r"C:\Windows\explorer.exe";

/// Where `drawn_at` draws, `right` and `down` from the corner.
fn area_at(right: i32, down: i32) -> RECT {
    RECT {
        left: right,
        top: down,
        right: right + 36,
        bottom: down + 36,
    }
}

fn drawn_at(program: &str, area: &RECT) -> Canvas {
    let canvas = Canvas::new(80, 80);
    BrowserIcon::of(program, 36).draw(canvas.dc, area);
    canvas
}

fn drawn(program: &str) -> Canvas {
    drawn_at(program, &area_at(2, 2))
}

#[test]
fn draws_the_icon_of_the_program_as_big_as_its_area_wherever_that_is() {
    let near = drawn(EXPLORER);
    assert!(near.colors(area_at(2, 2)).len() > 8, "no icon");
    let far = drawn_at(EXPLORER, &area_at(20, 40));
    assert!(near.pixels(area_at(2, 2)) == far.pixels(area_at(20, 40)));
    let left_of_it = RECT {
        right: 2,
        ..near.area()
    };
    assert_eq!(near.colors(left_of_it).len(), 1);
}

#[test]
fn draws_a_globe_for_a_program_that_is_gone_or_has_no_icon() {
    let [gone, without] = [r"C:\no\such.exe", r"C:\Windows\System32\whoami.exe"].map(drawn);
    let pixels = |canvas: &Canvas| canvas.pixels(canvas.area());
    assert!(gone.colors(gone.area()).len() > 8, "nothing");
    assert!(pixels(&gone) == pixels(&without));
    assert!(pixels(&gone) != pixels(&drawn(EXPLORER)));
}

#[test]
fn frees_the_icon() {
    let _alone = one_at_a_time();
    let icon = BrowserIcon::of(EXPLORER, 36);
    let handle = icon.0;
    drop(icon);
    let mut about = ICONINFO::default();
    // SAFETY: only asks whether there is such an icon.
    let known = unsafe { GetIconInfo(handle, &mut about) };
    assert_eq!(known, 0, "{}", unsafe { GetLastError() });
}
