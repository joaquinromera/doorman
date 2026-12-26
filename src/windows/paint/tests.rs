use super::{
    super::testing::{Canvas, choice},
    *,
};
use windows_sys::Win32::Foundation::COLORREF;

/// The picker drawn with `choices` at 100%, `down` rows below the first
/// highlighted, on a screen with room for three.
fn drawn(url: &str, choices: &[Choice], down: usize) -> (Canvas, Layout) {
    let view = (0..down).fold(View::new(choices.len(), 3), |view, _| view.down());
    let layout = Layout::new(96, view.shown());
    let fonts = Fonts::new(&layout);
    let canvas = Canvas::new(600, layout.height());
    let scene = Scene {
        url,
        choices,
        view,
        layout: &layout,
        fonts: &fonts,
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
    let (canvas, layout) = drawn("https://x.y", &rows(3), 1);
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
        assert!(has_text(&canvas, layout.indented(area)), "{position}");
    }
    assert_eq!(canvas.color(0, 0), color(COLOR_WINDOW));
}

#[test]
fn draws_the_rows_in_view() {
    let choices = rows(5);
    let picture = |from: usize, down| {
        let (canvas, layout) = drawn("https://x.y", &choices[from..], down);
        canvas.pixels(layout.row(2))
    };
    // Four rows down of five, the last of the three in view is the fifth.
    assert!(picture(0, 4) == picture(2, 2));
    assert!(picture(0, 4) != picture(0, 2));
}

#[test]
fn puts_a_subtitle_under_the_title_and_a_title_alone_in_the_middle() {
    let mut alone = choice("One", "whoami.exe");
    alone.profile = None;
    let (canvas, layout) = drawn("https://x.y", &[choice("One", "whoami.exe"), alone], 0);
    let written = |row| canvas.lines_with_text(layout.indented(layout.row(row)));
    let (both, alone) = (written(0), written(1));
    // As far from the top as from the bottom, give or take what hangs under
    // a line of text.
    let middle = (alone.start + alone.end) / 2;
    assert!((24..=32).contains(&middle), "{alone:?}");
    assert!(both.start < alone.start && both.end > alone.end, "{both:?}");
    let gaps = canvas.lines_without_text(layout.indented(layout.row(0)), both);
    assert!(gaps > 0, "the lines run into each other");
}

#[test]
fn says_so_when_there_are_no_rows() {
    let (canvas, layout) = drawn("https://x.y", &[], 0);
    assert!(has_text(&canvas, layout.indented(layout.row(0))));
    assert_eq!(
        canvas.color(12, 44),
        color(COLOR_WINDOW),
        "none highlighted"
    );
    let lines = canvas.lines_with_text(layout.row(0));
    assert!(lines.len() > 24, "on one line, cut off: {lines:?}");
}

#[test]
fn keeps_a_long_link_on_its_line() {
    let long = format!("https://x.y/{}", "a".repeat(100_000));
    let (canvas, layout) = drawn(&long, &rows(1), 0);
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
        let (canvas, layout) = drawn("https://x.y", &[choice(title, "whoami.exe")], 0);
        canvas.pixels(layout.row(0))
    };
    assert!(picture("One") != picture("Ode"));
    // Windows takes an & for a mark of its own, unless told not to.
    assert!(picture("R&") != picture("R"));
}
