//! The picker for one link: type to filter, arrows to move, Return or a
//! click to open, Escape to cancel. Losing focus does not cancel: window
//! managers where focus follows the mouse would drop the link.

use super::{
    keys::{self, Command},
    rows::Rows,
};
use doorman::{choice::Choice, launch};
use gtk::{gdk, glib, pango, prelude::*};
use std::rc::Rc;

const WIDTH: i32 = 600;

pub struct Picker {
    url: String,
    choices: Vec<Choice>,
    window: gtk::ApplicationWindow,
    search: gtk::Entry,
    rows: Rows,
    on_finish: Box<dyn Fn()>,
}

/// Show the picker for `url`; `on_finish` runs once something is picked or
/// the picker is dismissed.
pub fn show(
    app: &gtk::Application,
    url: String,
    choices: Vec<Choice>,
    on_finish: impl Fn() + 'static,
) -> Rc<Picker> {
    let picker = Rc::new(Picker::new(app, url, choices, Box::new(on_finish)));
    listen_to_search(&picker);
    listen_to_rows(&picker);
    listen_to_keys(&picker);
    listen_to_close(&picker);
    picker.show_matching_rows();
    picker.window.present();
    picker.search.grab_focus();
    picker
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

fn listen_to_keys(picker: &Rc<Picker>) {
    let keys = gtk::EventControllerKey::new();
    // Ahead of the search field, which would take the arrows.
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let this = picker.clone();
    keys.connect_key_pressed(move |_, key, _, modifiers| this.press(key, modifiers));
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

impl Picker {
    fn new(
        app: &gtk::Application,
        url: String,
        choices: Vec<Choice>,
        on_finish: Box<dyn Fn()>,
    ) -> Self {
        let (search, rows) = (search_entry(), Rows::new());
        let window = window(app, &content(&search, &url, rows.widget()));
        Self {
            url,
            choices,
            window,
            search,
            rows,
            on_finish,
        }
    }

    /// Act on a key the picker knows, and let the search field have the rest.
    fn press(&self, key: gdk::Key, modifiers: gdk::ModifierType) -> glib::Propagation {
        let Some(command) = keys::command(key, modifiers) else {
            return glib::Propagation::Proceed;
        };
        self.run(command);
        glib::Propagation::Stop
    }

    fn run(&self, command: Command) {
        match command {
            Command::Up => self.rows.move_highlight(false),
            Command::Down => self.rows.move_highlight(true),
            Command::Cancel => self.window.close(),
            Command::Open(position) => self.open(self.rows.choice_at(position)),
        }
    }

    /// Open the choice at `index`, if there is one, and go away.
    fn open(&self, index: Option<usize>) {
        let Some(choice) = index.map(|i| &self.choices[i]) else {
            return;
        };
        if let Err(error) = launch::open(&choice.target, &self.url) {
            eprintln!("doorman: could not open {}: {error}", choice.title());
        }
        self.window.close();
    }

    fn show_matching_rows(&self) {
        self.rows.show_matching(&self.choices, &self.search.text());
    }
}

fn window(app: &gtk::Application, content: &gtk::Box) -> gtk::ApplicationWindow {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Doorman")
        .decorated(false)
        .resizable(false)
        .child(content)
        .build();
    window.set_transient_for(Some(&unseen_parent()));
    window
}

/// Tiling window managers such as i3 float a window that has a parent, and
/// would otherwise stretch the picker over the screen.
fn unseen_parent() -> gtk::Window {
    let parent = gtk::Window::new();
    // The parent needs a surface to be named, but is never shown.
    WidgetExt::realize(&parent);
    parent
}

fn content(search: &gtk::Entry, url: &str, rows: &gtk::ListBox) -> gtk::Box {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 10);
    content.add_css_class("picker");
    content.set_size_request(WIDTH, -1);
    content.append(search);
    content.append(&link_label(url));
    content.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    content.append(rows);
    content
}

fn search_entry() -> gtk::Entry {
    let search = gtk::Entry::builder().placeholder_text("Open with…").build();
    search.set_icon_from_icon_name(
        gtk::EntryIconPosition::Primary,
        Some("system-search-symbolic"),
    );
    search.add_css_class("search");
    search
}

/// The link, shortened in the middle so both its site and its end show.
fn link_label(url: &str) -> gtk::Label {
    let link = gtk::Label::new(Some(url));
    link.set_ellipsize(pango::EllipsizeMode::Middle);
    link.set_max_width_chars(60);
    link.set_xalign(0.0);
    link.add_css_class("link");
    link
}

#[cfg(test)]
mod tests;
