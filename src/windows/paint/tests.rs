use super::{
    super::testing::{Canvas, choice},
    *,
};
use windows_sys::Win32::Foundation::COLORREF;

/// The picker drawn with `choices` at 100%, `down` rows below the first
/// highlighted, on a screen with room for three.
fn drawn(url: &str, choices: &mut [Choice], down: usize) -> (Canvas, Layout) {
    let mut rows = Rows::new(choices, 3);
    rows.view = (0..down).fold(rows.view, |view, _| view.down());
    drawn_rows(url, &rows)
}

fn drawn_rows(url: &str, rows: &Rows) -> (Canvas, Layout) {
    let layout = Layout::new(96, rows.view.shown());
    let fonts = Fonts::new(&layout);
    let canvas = Canvas::new(600, layout.height());
    let scene = Scene {
        url,
        rows,
        layout: &layout,
        fonts: &fonts,
        pictures: &Pictures::default(),
    };
    scene.draw(canvas.dc, &canvas.area());
    (canvas, layout)
}

fn color(index: SYS_COLOR_INDEX) -> COLORREF {
    // SAFETY: takes any index.
    unsafe { GetSysColor(index) }
}

/// Whether anything is drawn in `area` over its own background.
fn has_text(canvas: &Canvas, area: RECT) -> bool {
    canvas.colors(area).len() > 1
}

fn rows(count: usize) -> Vec<Choice> {
    let titles = ["One", "Two", "Three", "Four", "Five"];
    let rows = titles.iter().map(|title| choice(title, "whoami.exe"));
    rows.take(count).collect()
}

#[test]
fn writes_the_link_and_every_row_with_the_highlighted_one_filled() {
    let (canvas, layout) = drawn("https://x.y", &mut rows(3), 1);
    assert!(has_text(&canvas, layout.link()));
    for (position, fill) in [COLOR_WINDOW, COLOR_HIGHLIGHT, COLOR_WINDOW]
        .iter()
        .enumerate()
    {
        let area = layout.row(position as i32);
        assert_eq!(
            canvas.color(area.left, area.top),
            color(*fill),
            "{position}"
        );
        let parts = layout.parts(&area);
        assert!(has_text(&canvas, parts.picture), "{position}");
        assert!(has_text(&canvas, parts.names), "{position}");
        let line = parts.handle[0];
        let handle = canvas.color(line.left, line.top);
        assert_ne!(handle, color(*fill), "{position}");
    }
    assert_eq!(canvas.color(0, 0), color(COLOR_WINDOW));
}

#[test]
fn draws_the_rows_in_view() {
    let mut choices = rows(5);
    // Four rows down of five, the last of the three in view is the fifth.
    let mut names = |from, down| {
        let (canvas, layout) = drawn("https://x.y", &mut choices[from..], down);
        canvas.pixels(layout.parts(&layout.row(2)).names)
    };
    assert!(names(0, 4) == names(2, 2));
    assert!(names(0, 4) != names(0, 2));
}

#[test]
fn puts_a_subtitle_under_the_title_and_a_title_alone_in_the_middle() {
    let mut alone = choice("One", "whoami.exe");
    alone.profile = None;
    let (canvas, layout) = drawn("https://x.y", &mut [choice("One", "whoami.exe"), alone], 0);
    let written = |row| canvas.lines_with_text(layout.parts(&layout.row(row)).names);
    let (both, alone) = (written(0), written(1));
    // As far from the top as from the bottom, give or take what hangs under
    // a line of text.
    let middle = (alone.start + alone.end) / 2;
    assert!((24..=32).contains(&middle), "{alone:?}");
    assert!(both.start < alone.start && both.end > alone.end, "{both:?}");
    let gaps = canvas.lines_without_text(layout.parts(&layout.row(0)).names, both);
    assert!(gaps > 0, "the lines run into each other");
}

#[test]
fn says_so_when_there_are_no_rows() {
    let (canvas, layout) = drawn("https://x.y", &mut [], 0);
    assert!(has_text(&canvas, layout.indented(layout.row(0))));
    assert_eq!(
        canvas.color(12, 93),
        color(COLOR_WINDOW),
        "none highlighted"
    );
    let lines = canvas.lines_with_text(layout.row(0));
    assert!(lines.len() > 24, "on one line, cut off: {lines:?}");
}

#[test]
fn keeps_a_long_link_on_its_line() {
    let long = format!("https://x.y/{}", "a".repeat(100_000));
    let (canvas, layout) = drawn(&long, &mut rows(1), 0);
    let link = layout.link();
    let right_of_it = RECT {
        left: link.right,
        right: 600,
        ..link
    };
    assert!(!has_text(&canvas, right_of_it));
    assert!(has_text(&canvas, link));
}

#[test]
fn writes_a_title_in_full_and_as_it_is() {
    let picture = |title| {
        let (canvas, layout) = drawn("https://x.y", &mut [choice(title, "whoami.exe")], 0);
        canvas.pixels(layout.row(0))
    };
    assert!(picture("One") != picture("Ode"));
    // Windows takes an & for a mark of its own, unless told not to.
    assert!(picture("R&") != picture("R"));
}

#[test]
fn shows_the_keys_of_the_first_ten_rows() {
    let mut choices: Vec<_> = (0..11).map(|_| choice("Same", "whoami.exe")).collect();
    let mut rows = Rows::new(&mut choices, 3);
    let hints = |rows: &Rows| {
        let (canvas, layout) = drawn_rows("https://x.y", rows);
        let hint = |row| layout.parts(&layout.row(row)).hint;
        [0, 1, 2].map(|row| canvas.pixels(hint(row)))
    };
    let [_, second, third] = hints(&rows);
    assert!(second != third, "Ctrl+2 and Ctrl+3");
    rows.view = rows.view.scrolled(8);
    let [_, tenth, eleventh] = hints(&rows);
    assert!(tenth != eleventh);
    assert!(eleventh.iter().all(|&dot| dot == color(COLOR_WINDOW)));
}

#[test]
fn marks_which_rows_are_in_view_only_when_not_all_are() {
    let marked = |count| {
        let (canvas, layout) = drawn("https://x.y", &mut rows(count), 0);
        let first = layout.row(0);
        canvas.color(594, first.top) == color(COLOR_GRAYTEXT)
    };
    assert!(marked(4));
    assert!(!marked(3));
}

#[test]
fn draws_a_line_between_the_link_and_the_rows() {
    let (canvas, layout) = drawn("https://x.y", &mut rows(1), 0);
    let line = layout.line();
    assert_eq!(canvas.color(line.left, line.top), color(COLOR_3DLIGHT));
}

#[test]
fn says_so_when_the_search_leaves_no_row() {
    let mut choices = rows(3);
    let mut rows = Rows::new(&mut choices, 3);
    rows.show_matching("nothing");
    let (canvas, layout) = drawn_rows("https://x.y", &rows);
    assert!(has_text(&canvas, layout.indented(layout.row(0))));
}
