//! What the picker says where the rows would be when it has none to show.

use doorman::{choice::Choice, no_rows};
use gtk::prelude::*;

/// A line saying why no row is shown: there are no `choices`, or the search
/// matches none of them.
pub fn explanation(choices: &[Choice]) -> gtk::Label {
    wrapped_label(&no_rows::explanation(choices))
}

/// A label that takes more lines rather than widen the picker.
fn wrapped_label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_wrap(true);
    label.set_max_width_chars(60);
    label.set_xalign(0.0);
    label.add_css_class("empty");
    label
}
