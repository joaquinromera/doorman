//! One row: the profile's picture or the browser's icon, the profile in big
//! type and the browser in small type under it.

use super::avatar;
use doorman::choice::Choice;
use gtk::{pango, prelude::*};

/// A row for `choice`, showing the digit that opens it with Ctrl if it has
/// one and why it could not be opened if it was tried.
pub fn choice_row(choice: &Choice, digit: Option<u32>, failure: Option<&str>) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    row.add_css_class("choice");
    row.append(&avatar::choice_icon(choice));
    let titles = titles(choice);
    if let Some(reason) = failure {
        titles.append(&failure_line(reason));
    }
    row.append(&titles);
    if let Some(digit) = digit {
        row.append(&label(&format!("Ctrl+{digit}"), "hint"));
    }
    row.append(&handle());
    row
}

/// Where the row is grabbed to drag it. A click on it must not open the row.
fn handle() -> gtk::Image {
    let handle = gtk::Image::from_icon_name("list-drag-handle-symbolic");
    handle.add_css_class("handle");
    handle.set_tooltip_text(Some("Drag to reorder"));
    let click = gtk::GestureClick::new();
    click.connect_released(|click, _, _, _| {
        click.set_state(gtk::EventSequenceState::Claimed);
    });
    handle.add_controller(click);
    handle
}

fn titles(choice: &Choice) -> gtk::Box {
    let titles = gtk::Box::new(gtk::Orientation::Vertical, 1);
    titles.set_valign(gtk::Align::Center);
    titles.set_hexpand(true);
    titles.append(&filling_label(choice.title(), "title"));
    if !choice.subtitle().is_empty() {
        titles.append(&filling_label(choice.subtitle(), "subtitle"));
    }
    titles
}

/// Told by an icon and words in the row's own color: the red themes have for
/// errors cannot be read on a highlighted row.
fn failure_line(reason: &str) -> gtk::Box {
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    line.append(&gtk::Image::from_icon_name("dialog-warning-symbolic"));
    let words = format!("Could not open: {reason}");
    line.append(&filling_label(&words, "failure"));
    line
}

/// A label that takes the width there is and cuts longer text short, where
/// `label` asks for the width of all its text and would widen the picker.
fn filling_label(text: &str, class: &str) -> gtk::Label {
    let label = label(text, class);
    label.set_max_width_chars(1);
    label.set_hexpand(true);
    label
}

fn label(text: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_ellipsize(pango::EllipsizeMode::End);
    label.add_css_class(class);
    label
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linux::testing::{choice, texts};

    #[gtk::test]
    fn shows_the_profile_over_its_browser_with_the_shortcut() {
        let row = choice_row(&choice("Work", None), Some(2), None);
        assert_eq!(texts(row.upcast_ref()), ["Work", "Chrome", "Ctrl+2"]);
        assert!(row.last_child().unwrap().has_css_class("handle"));
    }

    #[gtk::test]
    fn shows_only_the_browser_without_a_profile_or_shortcut() {
        let mut plain = choice("unused", None);
        plain.profile = None;
        assert_eq!(
            texts(choice_row(&plain, None, None).upcast_ref()),
            ["Chrome"]
        );
    }

    #[gtk::test]
    fn says_under_the_browser_why_it_could_not_be_opened() {
        let row = choice_row(&choice("Work", None), None, Some("no such file"));
        let said = ["Work", "Chrome", "Could not open: no such file"];
        assert_eq!(texts(row.upcast_ref()), said);
        let titles = row.last_child().unwrap().prev_sibling().unwrap();
        let icon = titles.last_child().unwrap().first_child().unwrap();
        let icon = icon.downcast::<gtk::Image>().unwrap();
        let name = icon.icon_name();
        assert_eq!(name.as_deref(), Some("dialog-warning-symbolic"));
    }

    // shortcut: GTK 4 can't send a real press from a test, so this only runs
    // the claim; that a click on the handle opens nothing is tried by hand.
    #[gtk::test]
    fn claiming_a_click_on_the_handle_runs() {
        let handle = handle();
        let click = handle.observe_controllers().item(0).unwrap();
        let click = click.downcast::<gtk::GestureClick>().unwrap();
        click.emit_by_name::<()>("released", &[&1i32, &0f64, &0f64]);
    }
}
