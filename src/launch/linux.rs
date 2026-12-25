//! How Linux starts a browser apart from Doorman.

use gtk::glib;
use std::{
    os::unix::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
};

/// A browser that was not running starts as our child: keep it from writing
/// to the terminal Doorman was run from, and from getting its signals.
pub(super) fn detach(command: &mut Command) {
    command.stdin(Stdio::null()).process_group(0);
    command.stdout(Stdio::null()).stderr(Stdio::null());
}

/// Opens `url` with the Flatpak app whose exported command is `exported`. The
/// app sees only the folders it was granted, so Flatpak lends it a file that
/// is there. Any other link goes to the exported command: Flatpak refuses to
/// start the app over a file it cannot lend, where a browser says what is
/// wrong. An app removed since goes there too, for its start to fail.
pub(super) fn flatpak_command(exported: &str, args: &[String], url: &str) -> Command {
    if names_a_file(url) && Path::new(exported).exists() {
        lending_command(exported, args, url)
    } else {
        super::run(exported, args, url)
    }
}

/// Whether `url` leads to a file that is there, read as Flatpak reads it.
fn names_a_file(url: &str) -> bool {
    glib::filename_from_uri(url).is_ok_and(|(path, _)| path.is_file())
}

/// Has Flatpak lend the app the file of `url`, which goes between the marks
/// that the app's own desktop entry puts there.
fn lending_command(exported: &str, args: &[String], url: &str) -> Command {
    // Flatpak names the command it exports after the app's ID.
    let id = Path::new(exported).file_name().unwrap_or_default();
    // It knows a file's link by a scheme in small letters only.
    let link = format!("file{}", &url["file".len()..]);
    let mut flatpak = Command::new("flatpak");
    flatpak.args(["run", "--file-forwarding"]).arg(id);
    flatpak.args(args).args(["@@u", &link, "@@"]);
    flatpak
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{choice::Target, launch::command};
    use std::{env, fs, path::PathBuf, process};

    /// A folder of the test's own with what an installed Flatpak browser and
    /// a page leave there.
    struct Home(PathBuf);

    impl Home {
        fn new(test: &str) -> Self {
            let home = env::temp_dir().join(format!("doorman-{test}-{}", process::id()));
            fs::create_dir_all(&home).unwrap();
            fs::write(home.join("com.google.Chrome"), "").unwrap();
            fs::write(home.join("mi p\u{e1}gina.html"), "").unwrap();
            Self(home)
        }

        /// The link to `name` here, which is written as links write it.
        fn link(&self, name: &str) -> String {
            format!("file://{}/{name}", self.0.display())
        }

        /// The command that opens `url` in Chrome's private window.
        fn command(&self, url: &str) -> Vec<String> {
            let exported = self.exported();
            let args = FLAGS.map(String::from).to_vec();
            let command = command(&Target::Flatpak { exported, args }, url);
            let words = [command.get_program()]
                .into_iter()
                .chain(command.get_args());
            words.map(|word| word.to_string_lossy().into()).collect()
        }

        fn exported(&self) -> String {
            self.0.join("com.google.Chrome").to_string_lossy().into()
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    const FLAGS: [&str; 2] = ["--profile-directory=Default", "--incognito"];
    const PAGE: &str = "mi%20p%C3%A1gina.html";

    /// The command that has Flatpak lend Chrome the file of `link`.
    fn lending(link: &str) -> Vec<String> {
        let [profile, private] = FLAGS;
        let flatpak = ["flatpak", "run", "--file-forwarding", "com.google.Chrome"];
        let rest = [profile, private, "@@u", link, "@@"];
        flatpak.into_iter().chain(rest).map(String::from).collect()
    }

    #[test]
    fn has_flatpak_lend_the_app_a_file_that_is_there() {
        let home = Home::new("lent");
        let link = home.link(PAGE);
        assert_eq!(home.command(&link), lending(&link));
        let shouted = link.replacen("file", "FILE", 1);
        assert_eq!(home.command(&shouted), lending(&link));
    }

    #[test]
    fn runs_the_exported_command_for_what_flatpak_does_not_lend() {
        let home = Home::new("not-lent");
        let [gone, folder] = ["gone.html", ""].map(|name| home.link(name));
        for link in [&gone, &folder, "https://x.y/a?b=c"] {
            let [profile, private] = FLAGS;
            assert_eq!(
                home.command(link),
                [&home.exported(), profile, private, link]
            );
        }
    }

    #[test]
    fn runs_the_exported_command_of_an_app_that_is_gone_so_that_it_fails() {
        let home = Home::new("app-gone");
        fs::remove_file(home.exported()).unwrap();
        assert_eq!(home.command(&home.link(PAGE))[0], home.exported());
    }

    #[test]
    fn silences_what_it_launches() {
        let mut noisy = Command::new("/bin/sh");
        noisy.args(["-c", "echo out; echo err >&2"]);
        detach(&mut noisy);
        let output = noisy.output().unwrap();
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
    }
}
