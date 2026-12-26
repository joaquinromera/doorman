//! Opens a link with the picked choice.

use crate::choice::Target;
use std::{
    io,
    process::{Command, ExitStatus},
    thread,
};

#[cfg(any(target_os = "linux", target_os = "windows"))]
mod early_end;
#[cfg(target_os = "linux")]
mod linux;
mod row;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub use early_end::failure_told;
pub use row::{NotOpened, open_row_then};

/// Only web links and local files get through, since the URL ends up as a
/// program argument.
pub fn is_browsable(url: &str) -> bool {
    let scheme = url.split_once("://").map(|(scheme, _)| scheme);
    let browsable = |s: &str| {
        ["http", "https", "file"]
            .iter()
            .any(|b| s.eq_ignore_ascii_case(b))
    };
    scheme.is_some_and(browsable)
}

/// Open `url` with `target` without waiting for the browser.
pub fn open(target: &Target, url: &str) -> io::Result<()> {
    open_then(target, url, |_| ())
}

/// Open `url` with `target` without waiting either, and have `on_exit` hear,
/// on a thread of its own, how the program started for it ended. On macOS
/// that program only hands the link to the browser, so an error is a link
/// that went nowhere. On Windows it is the browser itself, which ends when it
/// is quit. On Linux it is that or what starts it, a script or `flatpak`,
/// which ends with the browser it started.
pub fn open_then(
    target: &Target,
    url: &str,
    on_exit: impl FnOnce(io::Result<()>) + Send + 'static,
) -> io::Result<()> {
    let mut command = command(target, url);
    #[cfg(target_os = "linux")]
    linux::detach(&mut command);
    #[cfg(target_os = "windows")]
    windows::detach(&mut command);
    let mut child = command.spawn()?;
    // Waited for even with nobody to tell, so finished launches don't linger
    // as zombie processes.
    thread::spawn(move || on_exit(ended_well(child.wait())));
    Ok(())
}

/// How a program ended, as a result: an exit that reports an error is one,
/// and says which.
fn ended_well(exit: io::Result<ExitStatus>) -> io::Result<()> {
    match exit? {
        status if status.success() => Ok(()),
        status => Err(io::Error::other(status.to_string())),
    }
}

fn command(target: &Target, url: &str) -> Command {
    match target {
        Target::Run { program, args } => run(program, args, url),
        #[cfg(target_os = "linux")]
        Target::Flatpak { exported, args } => linux::flatpak_command(exported, args, url),
        #[cfg(target_os = "macos")]
        Target::SafariProfile {
            item,
            window_prefix,
        } => crate::safari_open::in_profile_command(item, window_prefix.as_deref(), url),
        #[cfg(target_os = "macos")]
        Target::SafariPrivate => crate::safari_open::in_private_command(url),
    }
}

fn run(program: &str, args: &[String], url: &str) -> Command {
    let mut run = Command::new(program);
    run.args(args).arg(url);
    run
}

#[cfg(test)]
mod properties;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::mpsc::{self, Receiver};

    /// A program every system has, which exits at once whatever it is given.
    #[cfg(unix)]
    pub(crate) const PROGRAM_THAT_EXITS: &str = "/usr/bin/true";
    #[cfg(windows)]
    pub(crate) const PROGRAM_THAT_EXITS: &str = "whoami.exe";

    /// A program every system has, with the arguments that make it end well
    /// whatever link comes after them, and one that ends with an error.
    #[cfg(unix)]
    pub(crate) const ENDS_WELL: &[&str] = &["/usr/bin/true"];
    #[cfg(unix)]
    pub(crate) const FAILS: &[&str] = &["/usr/bin/false"];
    // rem makes a remark of the link, which is then not run.
    #[cfg(windows)]
    pub(crate) const ENDS_WELL: &[&str] = &["cmd.exe", "/c", "rem"];
    #[cfg(windows)]
    pub(crate) const FAILS: &[&str] = &["cmd.exe", "/c", "exit", "1", "&", "rem"];

    /// How each system words the end of `FAILS`.
    #[cfg(unix)]
    pub(crate) const HOW_IT_FAILS: &str = "exit status: 1";
    #[cfg(windows)]
    pub(crate) const HOW_IT_FAILS: &str = "exit code: 1";

    /// The target that runs `command`, a program and its arguments.
    pub(crate) fn target(command: &[&str]) -> Target {
        let args = command[1..].iter().map(|arg| (*arg).into()).collect();
        let program = command[0].into();
        Target::Run { program, args }
    }

    type Ended = io::Result<()>;

    /// What to hear the end of a program with, and where it then turns up.
    fn listener() -> (impl FnOnce(Ended) + Send + 'static, Receiver<Ended>) {
        let (tell, told) = mpsc::channel();
        (move |ended| tell.send(ended).unwrap(), told)
    }

    /// How the program of `target` ended, as `open_then` tells it.
    fn end_of(target: &Target) -> Ended {
        let (on_exit, told) = listener();
        open_then(target, "https://x.y", on_exit).unwrap();
        told.recv().unwrap()
    }

    #[test]
    fn lets_only_web_links_and_files_through() {
        assert!(is_browsable("https://example.com/a?b=c"));
        assert!(is_browsable("HTTP://example.com"));
        assert!(!is_browsable("--profile-directory=x"));
        assert!(is_browsable("file:///Users/me/page.html"));
        assert!(!is_browsable("javascript://alert(1)"));
    }

    #[test]
    fn reports_a_program_it_cannot_start() {
        assert!(open(&target(&[PROGRAM_THAT_EXITS]), "https://x.y").is_ok());
        assert!(open(&target(&["/nonexistent/browser"]), "https://x.y").is_err());
    }

    #[test]
    fn tells_how_the_program_it_started_ended() {
        assert!(end_of(&target(ENDS_WELL)).is_ok());
        let error = end_of(&target(FAILS)).unwrap_err();
        assert_eq!(error.to_string(), HOW_IT_FAILS);
    }

    #[test]
    fn tells_nothing_of_a_program_it_cannot_start() {
        let (on_exit, told) = listener();
        let unstartable = target(&["/nonexistent/browser"]);
        assert!(open_then(&unstartable, "https://x.y", on_exit).is_err());
        // Dropped unused: nothing was told and nothing ever will be.
        assert!(told.recv().is_err());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn opens_safari_windows_through_applescript() {
        let targets = [
            Target::SafariProfile {
                item: "New Work Window".into(),
                window_prefix: None,
            },
            Target::SafariPrivate,
        ];
        for target in targets {
            let command = command(&target, "https://x.y");
            assert!(command.get_args().any(|arg| arg == "/usr/bin/osascript"));
        }
    }

    #[test]
    fn puts_the_url_after_the_arguments() {
        let target = Target::Run {
            program: "/usr/bin/open".into(),
            args: vec!["-b".into(), "com.apple.Safari".into()],
        };
        let args: Vec<_> = command(&target, "https://x.y")
            .get_args()
            .map(|a| a.to_owned())
            .collect();
        assert_eq!(args, ["-b", "com.apple.Safari", "https://x.y"]);
    }
}
