//! Rows with more to say than fits the picker's width.

use super::*;

fn natural_width(picker: &Picker) -> i32 {
    picker.window.measure(gtk::Orientation::Horizontal, -1).1
}

#[gtk::test]
fn a_long_name_or_reason_does_not_widen_the_picker() {
    let long = "A profile with a very long name ".repeat(5);
    let picker = show_alone(vec![choice("Work", None), choice(&long, None)], || {});
    let short = show_alone(vec![choice("Work", None)], || {});
    assert_eq!(natural_width(&picker), natural_width(&short));
    picker.show_failure(0, &std::io::Error::other(long));
    assert_eq!(natural_width(&picker), natural_width(&short));
    picker.window.close();
    short.window.close();
}

#[gtk::test]
fn a_name_that_fits_is_shown_whole() {
    let picker = show_alone(vec![choice("Work and personal", None)], || {});
    wait_for_layout(&picker.window);
    let mut widgets = vec![picker.window.clone().upcast::<gtk::Widget>()];
    let mut cut = vec![];
    while let Some(widget) = widgets.pop() {
        widgets.extend(std::iter::successors(widget.first_child(), |w| {
            w.next_sibling()
        }));
        if let Some(label) = widget.downcast_ref::<gtk::Label>() {
            cut.extend(label.layout().is_ellipsized().then(|| label.text()));
        }
    }
    assert!(cut.is_empty(), "cut short: {cut:?}");
    picker.window.close();
}
