//! The Linux app: takes the links given to the default browser, shows a
//! picker for each in turn, and quits when none are left.

use super::picker;
use doorman::{all_choices, launch};
use gtk::{gdk, gio, glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    ffi::OsString,
    path::Path,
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
        let cwd = command_line.cwd().unwrap_or_default();
        let args = command_line.arguments().into_iter().skip(1);
        pick_for(app, &links, args.filter_map(|arg| url_of(arg, &cwd)));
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

/// The URL an argument stands for: a desktop may hand over a local file as a
/// plain path, relative to `cwd`.
fn url_of(arg: OsString, cwd: &Path) -> Option<String> {
    let file = cwd.join(&arg);
    if !file.is_file() {
        return arg.into_string().ok();
    }
    glib::filename_to_uri(&file, None).ok().map(Into::into)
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
    let display = gdk::Display::default().expect("GTK starts only with a display");
    let priority = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION;
    gtk::style_context_add_provider_for_display(&display, &style, priority);
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::linux::testing;

    #[gtk::test]
    fn shows_one_picker_at_a_time_for_the_browsable_links() {
        let (app, links) = (testing::application(), Rc::new(Links::default()));
        let urls = ["https://a.example", "javascript://x", "https://b.example"];
        pick_for(&app, &links, urls.into_iter().map(String::from));
        assert_eq!((app.windows().len(), links.waiting.borrow().len()), (1, 1));
        app.windows()[0].close();
        assert_eq!((app.windows().len(), links.waiting.borrow().len()), (1, 0));
        app.windows()[0].close();
        assert!(app.windows().is_empty() && !links.picking.get());
    }

    #[gtk::test]
    fn queues_a_link_that_arrives_while_a_picker_is_up() {
        let (app, links) = (testing::application(), Rc::new(Links::default()));
        for url in ["https://a.example", "https://b.example"] {
            pick_for(&app, &links, [url.to_string()].into_iter());
        }
        assert_eq!((app.windows().len(), links.waiting.borrow().len()), (1, 1));
        app.windows()[0].close();
        app.windows()[0].close();
    }

    #[gtk::test]
    fn loads_the_style_for_the_display() {
        load_style();
    }

    #[test]
    fn turns_file_paths_into_urls_and_leaves_the_rest() {
        let url = |arg: &str| url_of(arg.into(), Path::new("/etc")).unwrap();
        assert_eq!(url("hosts"), "file:///etc/hosts");
        assert_eq!(url("/etc/hosts"), "file:///etc/hosts");
        assert_eq!(url("https://x.y/a?b=c"), "https://x.y/a?b=c");
    }
}
