//! The Linux app: takes the links given to the default browser, opens each
//! by rule or shows a picker for it, in turn, and quits when none are left.

use super::{links::Links, opening, picker};
use doorman::{all_choices, choice::Choice, link::Link, link_queue::Queued};
use gtk::{gdk, gio, glib, prelude::*};
use std::{ffi::OsString, path::Path, rc::Rc};

const ID: &str = "io.github.joaquinromera.Doorman";

/// Run the app. A link clicked while a picker is up reaches this same
/// process, which queues it.
pub fn run() -> glib::ExitCode {
    let app = single_instance();
    app.connect_startup(|_| load_style());
    let links = Links::new(doorman::rules_file(), all_choices);
    app.connect_command_line(move |app, command_line| {
        let cwd = command_line.cwd().unwrap_or_default();
        let args = command_line.arguments().into_iter().skip(1);
        take_links(app, &links, args.filter_map(|arg| url_of(arg, &cwd)));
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

/// Queue the links that can be browsed, and work through them.
fn take_links(app: &gtk::Application, links: &Rc<Links>, urls: impl Iterator<Item = String>) {
    links.add(urls);
    work_through_waiting_links(app, links);
}

/// Open the waiting links as the rules say, up to one that needs the picker,
/// and show it. Nothing while a picker is up: it does this when it is done.
/// With no link left and no window up, the app quits by itself.
pub fn work_through_waiting_links(app: &gtk::Application, links: &Rc<Links>) {
    // Found once: nothing changes between links opened back to back.
    let mut found = None;
    let next = || links.queue.borrow_mut().take_next();
    while let Some(queued) = next() {
        let choices = found.take().unwrap_or_else(links.find_choices);
        if !opening::opened_by_rule(app, links, &queued, &choices) {
            return show_picker(app, links, queued, choices);
        }
        found = Some(choices);
    }
}

fn show_picker(
    app: &gtk::Application,
    links: &Rc<Links>,
    queued: Queued<Link>,
    choices: Vec<Choice>,
) {
    links.queue.borrow_mut().picker_shown();
    let (next_app, next_links) = (app.clone(), links.clone());
    let on_finish = move || {
        next_links.queue.borrow_mut().picker_gone();
        work_through_waiting_links(&next_app, &next_links);
    };
    let Link { url, failure, .. } = queued.link.clone();
    let (picked_app, picked_links) = (app.clone(), links.clone());
    let on_pick =
        move |row: &Choice| opening::open_picked(&picked_app, &picked_links, &queued, row);
    let launches = links.launches.clone();
    let picker = picker::show(app, &url, choices, launches, on_pick, on_finish);
    failure.inspect(|(row, why)| picker.show_failure(row, &why.reason));
}

pub fn load_style() {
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
    use std::{
        env, fs,
        path::PathBuf,
        time::{Duration, Instant},
    };

    /// Links no rule opens, with the rows this machine has.
    fn links() -> Rc<Links> {
        Links::new("/nonexistent/rules.json".into(), all_choices)
    }

    /// Links with a rules file of their own for one test: a rule for
    /// "rule.example" and one for "home.example", and the rows they name,
    /// Work and Home, which run /usr/bin/true.
    fn links_with_rules(test: &str) -> (Rc<Links>, PathBuf) {
        let name = format!("doorman-app-{test}-{}.json", std::process::id());
        let file = env::temp_dir().join(name);
        let rules = r#"[{"url":"rule.example","browser":"Chrome","profile":"Work"},
            {"url":"home.example","browser":"Chrome","profile":"Home"}]"#;
        fs::write(&file, rules).unwrap();
        let links = Links::new(file.clone(), || {
            ["Work", "Home"]
                .map(|title| testing::choice(title, None))
                .into()
        });
        (links, file)
    }

    /// Close the pickers one after another, each the only one up. How many
    /// there were, giving up at ten.
    fn close_each_picker(app: &gtk::Application) -> usize {
        let up = || app.windows().into_iter().next();
        let closed = std::iter::from_fn(up).inspect(|picker| {
            assert_eq!(app.windows().len(), 1);
            picker.close();
        });
        closed.take(10).count()
    }

    #[gtk::test]
    fn shows_one_picker_at_a_time_for_the_browsable_links() {
        let (app, links) = (testing::application(), links());
        let urls = ["https://a.example", "javascript://x", "https://b.example"];
        take_links(&app, &links, urls.into_iter().map(String::from));
        assert_eq!(close_each_picker(&app), 2);
    }

    #[gtk::test]
    fn queues_a_link_that_arrives_while_a_picker_is_up() {
        let (app, links) = (testing::application(), links());
        for url in ["https://a.example", "https://b.example"] {
            take_links(&app, &links, [url.to_string()].into_iter());
        }
        assert_eq!(close_each_picker(&app), 2);
        // With none up, the next link gets its picker at once.
        take_links(&app, &links, ["https://c.example".into()].into_iter());
        assert_eq!(close_each_picker(&app), 1);
    }

    #[gtk::test]
    fn opens_a_link_by_rule_without_a_picker_and_asks_for_the_next() {
        let (app, (links, rules)) = (testing::application(), links_with_rules("one"));
        let urls = ["https://rule.example/a", "https://other.example"];
        take_links(&app, &links, urls.into_iter().map(String::from));
        // The first went to its row; only the second got a picker.
        assert_eq!(close_each_picker(&app), 1);
        fs::remove_file(rules).unwrap();
    }

    #[gtk::test]
    fn shows_no_picker_when_rules_open_every_link() {
        let (app, (links, rules)) = (testing::application(), links_with_rules("all"));
        let urls = ["rule.example/a", "rule.example/b", "home.example"];
        let urls = urls.map(|url| format!("https://{url}"));
        take_links(&app, &links, urls.into_iter());
        assert_eq!(close_each_picker(&app), 0);
        // Two rows were given them, and each may take the keyboard.
        let losses = [1, 2, 3].map(|s| Instant::now() + Duration::from_secs(s));
        let blamed = losses.map(|loss| links.launches.blame_one(loss));
        assert_eq!(blamed, [true, true, false]);
        fs::remove_file(rules).unwrap();
    }

    #[gtk::test]
    fn loads_the_style_for_the_display() {
        // Without the style both letters take the theme's one text color,
        // light or dark, so they cannot be black and white at once.
        let letter = |class| {
            let letter = gtk::Label::new(Some("W"));
            letter.add_css_class(class);
            letter
        };
        let (on_light, on_dark) = (letter("on-light"), letter("on-dark"));
        let both = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        both.append(&on_light);
        both.append(&on_dark);
        let window = gtk::Window::builder().child(&both).build();
        load_style();
        let colors = (on_light.color(), on_dark.color());
        assert_eq!(colors, (gdk::RGBA::BLACK, gdk::RGBA::WHITE));
        window.destroy();
    }

    #[test]
    fn turns_file_paths_into_urls_and_leaves_the_rest() {
        let url = |arg: &str| url_of(arg.into(), Path::new("/etc")).unwrap();
        assert_eq!(url("hosts"), "file:///etc/hosts");
        assert_eq!(url("/etc/hosts"), "file:///etc/hosts");
        assert_eq!(url("https://x.y/a?b=c"), "https://x.y/a?b=c");
    }
}
