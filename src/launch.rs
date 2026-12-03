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
    let mut child = command(target, url).spawn()?;
    // Reap it so finished launches don't linger as zombie processes.
    thread::spawn(move || child.wait());
    Ok(())
}

fn command(target: &Target, url: &str) -> Command {
    match target {
        Target::Run { program, args } => {
            let mut run = Command::new(program);
            run.args(args).arg(url);
            run
        }
        #[cfg(target_os = "macos")]
        Target::SafariProfile(index) => crate::safari::open_in_profile_command(*index, url),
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
