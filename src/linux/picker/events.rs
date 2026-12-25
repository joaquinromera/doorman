//! What a picker listens to: typing, clicks, drags, keys, its window closing
//! and the loss of the keyboard.

use super::Picker;
use crate::linux::{drag, lost_keyboard};
use gtk::{glib, prelude::*};
use std::rc::Rc;

/// Have `picker` act on all of them.
pub fn listen(picker: &Rc<Picker>) {
    listen_to_search(picker);
    listen_to_rows(picker);
    listen_to_drops(picker);
    listen_to_keys(picker);
    listen_to_close(picker);
    listen_to_lost_keyboard(picker);
}

fn listen_to_search(picker: &Rc<Picker>) {
    let this = picker.clone();
    picker
        .search
        .connect_changed(move |_| this.show_matching_rows());
    let this = picker.clone();
    // Return with nothing matching leaves the picker up to search again.
    picker.search.connect_activate(move |_| {
        this.open(this.rows.highlighted_choice());
    });
}

fn listen_to_rows(picker: &Rc<Picker>) {
    let this = picker.clone();
    picker.rows.widget().connect_row_activated(move |_, row| {
        this.open(this.rows.choice_at(row.index() as usize));
    });
}

fn listen_to_drops(picker: &Rc<Picker>) {
    let (this, that) = (picker.clone(), picker.clone());
    let carry = move |position| that.rows.choice_at(position);
    drag::on_row_dropped(picker.rows.widget(), carry, move |choice, onto| {
        if this.move_row(choice, onto) {
            this.keep_order.get()(&this.choices.borrow());
        }
    });
}

/// The name of the picker's key controller, apart from those GTK adds.
pub const KEYS: &str = "picker-keys";

fn listen_to_keys(picker: &Rc<Picker>) {
    let keys = gtk::EventControllerKey::new();
    keys.set_name(Some(KEYS));
    // Ahead of the search field, which would take the arrows.
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let this = picker.clone();
    keys.connect_key_pressed(move |_, key, code, modifiers| this.press(key, code, modifiers));
    picker.window.add_controller(keys);
}

/// Closing the window, by Escape or the window manager, moves on to the next
/// link.
fn listen_to_close(picker: &Rc<Picker>) {
    let this = picker.clone();
    picker.window.connect_close_request(move |window| {
        // The next window must exist before this one goes, or the app quits.
        (this.on_finish)();
        window.destroy();
        glib::Propagation::Stop
    });
}

/// Have a picker that loses the keyboard just after a launch ask the window
/// manager for it.
fn listen_to_lost_keyboard(picker: &Rc<Picker>) {
    let launches = picker.launches.clone();
    lost_keyboard::when_lost_after_launch(&picker.window, launches, GtkWindowExt::present);
}
