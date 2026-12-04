//! Opens a link with the picked choice.

use crate::choice::Target;
use std::{io, process::Command, thread};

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
    let mut command = command(target, url);
    #[cfg(target_os = "linux")]
    detach(&mut command);
    let mut child = command.spawn()?;
    // Reap it so finished launches don't linger as zombie processes.
    thread::spawn(move || child.wait());
    Ok(())
}

/// A browser that was not running starts as our child: keep it from writing
/// to the terminal Doorman was run from, and from getting its signals.
#[cfg(target_os = "linux")]
fn detach(command: &mut Command) {
    use std::{os::unix::process::CommandExt, process::Stdio};
    command.stdin(Stdio::null()).process_group(0);
    command.stdout(Stdio::null()).stderr(Stdio::null());
}

fn command(target: &Target, url: &str) -> Command {
    match target {
        Target::Run { program, args } => {
            let mut run = Command::new(program);
            run.args(args).arg(url);
            run
        }
        #[cfg(target_os = "macos")]
        Target::SafariProfile(item) => crate::safari_open::in_profile_command(item, url),
        #[cfg(target_os = "macos")]
        Target::SafariPrivate => crate::safari_open::in_private_command(url),
        #[cfg(target_os = "macos")]
        Target::Settings(pane) => {
            let mut open = Command::new("/usr/bin/open");
            open.arg(pane);
            open
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lets_only_web_links_and_files_through() {
        assert!(is_browsable("https://example.com/a?b=c"));
        assert!(is_browsable("HTTP://example.com"));
        assert!(!is_browsable("--profile-directory=x"));
        assert!(is_browsable("file:///Users/me/page.html"));
        assert!(!is_browsable("javascript://alert(1)"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn silences_what_it_launches() {
        let mut noisy = Command::new("/bin/sh");
        noisy.args(["-c", "echo out; echo err >&2"]);
        detach(&mut noisy);
        let output = noisy.output().unwrap();
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
    }

    fn run(program: &str) -> Target {
        let (program, args) = (program.into(), vec![]);
        Target::Run { program, args }
    }

    #[test]
    fn reports_a_program_it_cannot_start() {
        assert!(open(&run("/usr/bin/true"), "https://x.y").is_ok());
        assert!(open(&run("/nonexistent/browser"), "https://x.y").is_err());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn opens_safari_windows_through_applescript() {
        let targets = [
            Target::SafariProfile("New Work Window".into()),
            Target::SafariPrivate,
        ];
        for target in targets {
            let command = command(&target, "https://x.y");
            assert_eq!(command.get_program(), "/usr/bin/osascript");
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn opens_a_settings_pane_without_the_link() {
        let pane = "x-apple.systempreferences:com.apple.preference.security";
        let command = command(&Target::Settings(pane.into()), "https://x.y");
        assert_eq!(command.get_program(), "/usr/bin/open");
        assert_eq!(command.get_args().collect::<Vec<_>>(), [pane]);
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
