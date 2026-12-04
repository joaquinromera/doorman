//! One row: the profile's picture or the browser's icon, the profile in big
//! type and the browser in small type under it.

use super::avatar;
use doorman::choice::Choice;
use gtk::{pango, prelude::*};

/// A row for `choice`, showing its Ctrl shortcut if it has one.
pub fn choice_row(choice: &Choice, shortcut: Option<usize>) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    row.add_css_class("choice");
    row.append(&avatar::choice_icon(choice));
    row.append(&titles(choice));
    if let Some(number) = shortcut {
        row.append(&label(&format!("Ctrl+{number}"), "hint"));
    }
    row
}

fn titles(choice: &Choice) -> gtk::Box {
    let titles = gtk::Box::new(gtk::Orientation::Vertical, 1);
    titles.set_valign(gtk::Align::Center);
    titles.set_hexpand(true);
    titles.append(&label(choice.title(), "title"));
    if !choice.subtitle().is_empty() {
        titles.append(&label(choice.subtitle(), "subtitle"));
    }
    titles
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
    use crate::linux::testing::choice;

    /// The text of every label inside `widget`, top to bottom.
    fn texts(widget: &gtk::Widget) -> Vec<String> {
        if let Some(label) = widget.downcast_ref::<gtk::Label>() {
            return vec![label.text().into()];
        }
        let children = std::iter::successors(widget.first_child(), |w| w.next_sibling());
        children.flat_map(|child| texts(&child)).collect()
    }

    #[gtk::test]
    fn shows_the_profile_over_its_browser_with_the_shortcut() {
        let row = choice_row(&choice("Work", None), Some(2));
        assert_eq!(texts(row.upcast_ref()), ["Work", "Chrome", "Ctrl+2"]);
    }

    #[gtk::test]
    fn shows_only_the_browser_without_a_profile_or_shortcut() {
        let mut plain = choice("unused", None);
        plain.profile = None;
        assert_eq!(texts(choice_row(&plain, None).upcast_ref()), ["Chrome"]);
    }
}
