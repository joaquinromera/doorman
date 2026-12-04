//! The window of one picker: a search field, the link being opened, a line,
//! then the rows.

use gtk::{pango, prelude::*};

const WIDTH: i32 = 600;

pub fn window(app: &gtk::Application, content: &gtk::Box) -> gtk::ApplicationWindow {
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

pub fn content(search: &gtk::Entry, url: &str, rows: &gtk::ListBox) -> gtk::Box {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 10);
    content.add_css_class("picker");
    content.set_size_request(WIDTH, -1);
    content.append(search);
    content.append(&link_label(url));
    content.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    content.append(rows);
    content
}

pub fn search_entry() -> gtk::Entry {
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
