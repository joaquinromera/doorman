use super::*;

fn sides(area: RECT) -> [i32; 4] {
    [area.left, area.top, area.right, area.bottom]
}

#[test]
fn puts_the_rows_under_the_link_under_the_search_and_grows_with_the_scale() {
    let plain = Layout::new(96, 3);
    assert_eq!(sides(plain.search()), [24, 18, 576, 46]);
    assert_eq!(sides(plain.link()), [24, 52, 576, 80]);
    assert_eq!(sides(plain.line()), [12, 86, 588, 87]);
    assert_eq!(sides(plain.row(0)), [12, 93, 588, 149]);
    assert_eq!(sides(plain.row(2)), [12, 205, 588, 261]);
    assert_eq!([plain.width(), plain.height()], [600, 273]);
    let half_as_big_again = Layout::new(144, 3);
    assert_eq!(sides(half_as_big_again.search()), [36, 27, 864, 69]);
    assert_eq!(sides(half_as_big_again.row(2)), [18, 307, 882, 391]);
    assert_eq!(half_as_big_again.height(), 409);
}

#[test]
fn keeps_the_scale_with_other_rows() {
    let changed = Layout::new(144, 3).with_rows(1);
    assert_eq!(changed.height(), Layout::new(144, 1).height());
}

#[test]
fn puts_two_lines_in_a_row_one_right_under_the_other() {
    let layout = Layout::new(144, 3);
    let (upper, lower) = layout.lines(layout.row(1));
    assert_eq!(sides(upper), [18, 233, 882, 269]);
    assert_eq!(sides(lower), [18, 269, 882, 297]);
}

#[test]
fn puts_the_picture_left_of_the_names_and_the_keys_and_the_handle_right() {
    let layout = Layout::new(96, 3);
    let parts = layout.parts(&layout.row(0));
    assert_eq!(sides(parts.picture), [24, 103, 60, 139]);
    assert_eq!(sides(layout.badge(&parts.picture)), [45, 124, 63, 142]);
    assert_eq!(sides(parts.names), [72, 93, 488, 149]);
    assert_eq!(sides(parts.hint), [500, 93, 548, 149]);
    let lines = parts.handle.map(sides);
    let line = |top| [560, top, 576, top + 1];
    assert_eq!(lines, [116, 120, 124].map(line));
}

#[test]
fn marks_beside_the_rows_which_are_in_view() {
    let layout = Layout::new(96, 2);
    let view = View::new(8, 2);
    // The rows go from 93 to 205.
    assert_eq!(sides(layout.thumb(&view)), [592, 93, 596, 121]);
    assert_eq!(sides(layout.thumb(&view.scrolled(9))), [592, 177, 596, 205]);
}

#[test]
fn keeps_a_place_for_what_is_said_without_rows() {
    assert_eq!(Layout::new(96, 0).height(), Layout::new(96, 1).height());
}

#[test]
fn finds_as_many_rows_as_fit() {
    let height = Layout::new(144, 4).height();
    assert_eq!(Layout::rows_fitting(144, height), 4);
    assert_eq!(Layout::rows_fitting(144, height - 1), 3);
    assert_eq!(Layout::rows_fitting(144, 10), 0);
}

#[test]
fn is_in_the_middle_of_a_screen_wherever_that_is() {
    let screen = RECT {
        left: -1000,
        top: 100,
        right: 0,
        bottom: 1100,
    };
    let window = Layout::new(96, 3).centered_in(&screen);
    assert_eq!(sides(window), [-800, 463, -200, 736]);
}

#[test]
fn tells_the_row_at_a_point() {
    let layout = Layout::new(96, 3);
    let row_at = |x, y| layout.row_at(POINT { x, y });
    assert_eq!([row_at(12, 93), row_at(587, 148)], [Some(0); 2]);
    assert_eq!(row_at(300, 149), Some(1));
    assert_eq!(row_at(300, 260), Some(2));
    let beside = [(11, 100), (588, 100), (300, 92), (300, 261)];
    assert_eq!(beside.map(|(x, y)| row_at(x, y)), [None; 4]);
}

#[test]
fn tells_the_row_whose_handle_is_at_a_point() {
    let layout = Layout::new(96, 3);
    let handle_at = |x, y| layout.handle_at(POINT { x, y });
    assert_eq!(
        [handle_at(548, 93), handle_at(587, 210)],
        [Some(0), Some(2)]
    );
    assert_eq!([handle_at(547, 93), handle_at(588, 93)], [None; 2]);
}

#[test]
fn tells_the_row_nearest_to_a_height_and_whether_that_is_past_them_all() {
    let layout = Layout::new(96, 3);
    let near = [-500, 92, 93, 148, 149, 260, 261, 900];
    let nearest = near.map(|y| layout.nearest_to(y));
    assert_eq!(nearest, [0, 0, 0, 0, 1, 2, 2, 2]);
    let beyond = near.map(|y| layout.beyond_the_rows(y));
    assert_eq!(beyond, [-1, -1, 0, 0, 0, 0, 1, 1]);
}
