//! What Doorman is started for.

use super::{app, default_browser, file_link, message, registration, registry::Registry};
use doorman::launch;
use std::{collections::VecDeque, env, io, path::Path, process::ExitCode};

#[derive(Debug, PartialEq)]
pub enum Errand {
    /// Opened by itself: to become the default browser.
    Offer,
    /// For the installer.
    Register,
    /// For the uninstaller.
    Unregister,
    /// The links to open, none if it was given only what it does not open.
    Open(VecDeque<String>),
}

impl Errand {
    /// The one that `args`, the program's name left out, ask for.
    pub fn of(args: &[String]) -> Self {
        match args {
            [] => Self::Offer,
            [only] if only == "--register" => Self::Register,
            [only] if only == "--unregister" => Self::Unregister,
            links => Self::Open(links.iter().filter_map(|arg| link_in(arg)).collect()),
        }
    }

    /// Run it, with `open` for what Windows is to open. Fails if it did.
    pub fn run(self, registry: &Registry, open: fn(&str) -> io::Result<()>) -> ExitCode {
        let program = env::current_exe;
        let done = match self {
            Self::Offer => program().and_then(|program| offer(registry, &program, open)),
            Self::Register => program().and_then(|program| registration::add(registry, &program)),
            Self::Unregister => registration::remove(registry),
            Self::Open(urls) => {
                app::run(urls);
                Ok(())
            }
        };
        done.map_or(ExitCode::FAILURE, |()| ExitCode::SUCCESS)
    }
}

/// Offer `program` as the default browser, and say so if that fails: the
/// user opened it and would see nothing.
fn offer(registry: &Registry, program: &Path, open: fn(&str) -> io::Result<()>) -> io::Result<()> {
    let offered = default_browser::offer(registry, program, default_browser::is_doorman(), open);
    offered.inspect_err(|why| message::show(&why_not_offered(why)))
}

fn why_not_offered(why: &io::Error) -> String {
    format!("Doorman could not offer to be the default browser: {why}")
}

/// The link that `arg` is, or that leads to the file it is: Windows gives
/// pages as paths.
fn link_in(arg: &str) -> Option<String> {
    if launch::is_browsable(arg) {
        return Some(arg.into());
    }
    file_link::to(arg)
}

#[cfg(test)]
mod tests {
    use super::{
        super::testing::{ScratchRegistry, in_time, on_screen::dismiss_box, one_at_a_time},
        *,
    };
    use std::thread;

    fn errand(args: &[&str]) -> Errand {
        Errand::of(&args.iter().map(ToString::to_string).collect::<Vec<_>>())
    }

    fn links(urls: &[&str]) -> Errand {
        Errand::Open(urls.iter().map(ToString::to_string).collect())
    }

    #[test]
    fn is_told_by_the_arguments() {
        assert_eq!(errand(&[]), Errand::Offer);
        assert_eq!(errand(&["--register"]), Errand::Register);
        assert_eq!(errand(&["--unregister"]), Errand::Unregister);
        assert_eq!(errand(&["https://x.y"]), links(&["https://x.y"]));
        let page = links(&["file:///C:/a%20b/c.html"]);
        assert_eq!(errand(&[r"C:\a b\c.html"]), page);
    }

    #[test]
    fn is_none_for_what_cannot_be_opened() {
        for arg in ["", "javascript://alert(1)", "page.html", "--registers"] {
            assert_eq!(errand(&[arg]), links(&[]), "{arg}");
        }
        assert_eq!(
            errand(&["--register", "https://x.y"]),
            links(&["https://x.y"])
        );
    }

    #[test]
    fn registers_this_program_until_told_otherwise() {
        let registry = ScratchRegistry::new("errands");
        let this = env::current_exe().ok();
        for errand in [Errand::Register, Errand::Offer] {
            assert_eq!(errand.run(&registry, |_| Ok(())), ExitCode::SUCCESS);
            assert_eq!(registration::program(&registry), this);
            assert_eq!(
                Errand::Unregister.run(&registry, |_| Ok(())),
                ExitCode::SUCCESS
            );
            assert_eq!(registration::program(&registry), None);
        }
    }

    #[test]
    fn says_why_it_could_not_offer_itself() {
        let _alone = one_at_a_time();
        // No key is open there.
        let registry = Registry::below(std::ptr::null_mut());
        let why = registration::add(&registry, Path::new("a")).unwrap_err();
        let text = format!("Doorman could not offer to be the default browser: {why}");
        let dismissed = thread::spawn(move || dismiss_box(&text));
        let code = in_time(|| Errand::Offer.run(&registry, |_| Ok(())));
        assert!(dismissed.join().unwrap());
        assert_eq!(code, ExitCode::FAILURE);
    }
}
