//! The Linux app: takes the links given to the default browser, shows a
//! picker for each in turn, and quits when none are left.

use super::picker;
use doorman::{all_choices, launch};
use gtk::{gdk, gio, glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};

const ID: &str = "io.github.joaquinromera.Doorman";

#[derive(Default)]
struct Links {
    waiting: RefCell<VecDeque<String>>,
    picking: Cell<bool>,
}

/// Run the app. A link clicked while a picker is up reaches this same
/// process, which queues it.
pub fn run() -> glib::ExitCode {
    let app = single_instance();
    app.connect_startup(|_| load_style());
    let links = Rc::new(Links::default());
    app.connect_command_line(move |app, command_line| {
        let args = command_line.arguments().into_iter().skip(1);
        pick_for(app, &links, args.filter_map(|a| a.into_string().ok()));
        glib::ExitCode::SUCCESS
    });
    app.run()
}

/// An application whose later launches hand their arguments to the first.
fn single_instance() -> gtk::Application {
    let flags = gio::ApplicationFlags::HANDLES_COMMAND_LINE;
    let app = gtk::Application::builder().application_id(ID);
    app.flags(flags).build()
}

fn pick_for(app: &gtk::Application, links: &Rc<Links>, urls: impl Iterator<Item = String>) {
    let browsable = urls.filter(|url| launch::is_browsable(url));
    links.waiting.borrow_mut().extend(browsable);
    if !links.picking.get() {
        show_next_picker(app, links);
    }
}

fn show_next_picker(app: &gtk::Application, links: &Rc<Links>) {
    let url = links.waiting.borrow_mut().pop_front();
    links.picking.set(url.is_some());
    let Some(url) = url else { return };
    let (next_app, next_links) = (app.clone(), links.clone());
    let on_finish = move || show_next_picker(&next_app, &next_links);
    picker::show(app, url, all_choices(), on_finish);
}

fn load_style() {
    let style = gtk::CssProvider::new();
    style.load_from_string(include_str!("style.css"));
    if let Some(display) = gdk::Display::default() {
        let priority = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION;
        gtk::style_context_add_provider_for_display(&display, &style, priority);
    }
}
