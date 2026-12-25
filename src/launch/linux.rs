//! How Linux starts a browser apart from Doorman.

use std::{
    os::unix::process::CommandExt,
    process::{Command, Stdio},
};

/// A browser that was not running starts as our child: keep it from writing
/// to the terminal Doorman was run from, and from getting its signals.
pub(super) fn detach(command: &mut Command) {
    command.stdin(Stdio::null()).process_group(0);
    command.stdout(Stdio::null()).stderr(Stdio::null());
}

/// Runs the Flatpak app `id` with `args`, then `url`. A Flatpak sees only the
/// folders it was granted, so the link goes between the marks its desktop
/// entry puts there too: Flatpak then lends the app the file of a `file:`
/// link, and passes any other link on as it is.
pub(super) fn flatpak_command(id: &str, args: &[String], url: &str) -> Command {
    let mut flatpak = Command::new("flatpak");
    flatpak.args(["run", "--file-forwarding", id]).args(args);
    flatpak.args(["@@u", url, "@@"]);
    flatpak
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{choice::Target, launch::command};

    #[test]
    fn silences_what_it_launches() {
        let mut noisy = Command::new("/bin/sh");
        noisy.args(["-c", "echo out; echo err >&2"]);
        detach(&mut noisy);
        let output = noisy.output().unwrap();
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
    }

    #[test]
    fn has_flatpak_lend_the_app_the_file_of_a_link() {
        let target = Target::Flatpak {
            id: "com.google.Chrome".into(),
            args: vec!["--profile-directory=Default".into(), "--incognito".into()],
        };
        for url in ["file:///home/me/a%20page.html", "https://x.y/a?b=c"] {
            let command = command(&target, url);
            assert_eq!(command.get_program(), "flatpak");
            let (work, private) = ("--profile-directory=Default", "--incognito");
            let app = ["run", "--file-forwarding", "com.google.Chrome"];
            let given: Vec<_> = command.get_args().collect();
            assert_eq!(
                given,
                [&app[..], &[work, private, "@@u", url, "@@"]].concat()
            );
        }
    }
}
