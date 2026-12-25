//! Where Linux keeps Chromium-family browsers and how it opens a profile.

use super::Browser;
use crate::choice::{Choice, Target};
use std::{
    fs::{self, File},
    io::Read,
    path::Path,
    slice,
};

pub const BROWSERS: &[Browser] = &[
    Browser {
        name: "Chrome",
        apps: &["google-chrome-stable"],
        data_dir: "google-chrome",
    },
    Browser {
        name: "Brave",
        apps: &["brave-browser"],
        data_dir: "BraveSoftware/Brave-Browser",
    },
    Browser {
        name: "Edge",
        apps: &["microsoft-edge-stable"],
        data_dir: "microsoft-edge",
    },
    Browser {
        name: "Vivaldi",
        apps: &["vivaldi-stable"],
        data_dir: "vivaldi",
    },
    Browser {
        name: "Chromium",
        // Fedora's package has only the second.
        apps: &["chromium", "chromium-browser"],
        data_dir: "chromium",
    },
];

/// Snaps, found in /snap/bin, with data under the home folder. Both were run
/// on Ubuntu 26.04, on 2026-12-24.
// shortcut: /snap/bin only; distros that mount snaps elsewhere need theirs.
pub const SNAPS: &[Browser] = &[
    // The folder the snap's launcher moves the data to: launcher/
    // chromium.launcher in git.launchpad.net/~chromium-team/chromium-browser/
    // +git/snap-from-source
    Browser {
        name: "Chromium",
        apps: &["chromium"],
        data_dir: "snap/chromium/common/chromium",
    },
    Browser {
        name: "Brave",
        apps: &["brave"],
        data_dir: "snap/brave/current/.config/BraveSoftware/Brave-Browser",
    },
];

/// Flatpaks, found in an installation's exports/bin under their Flathub ID,
/// with data under ~/.var/app: Flatpak sets XDG_CONFIG_HOME to <id>/config
/// there (docs.flatpak.org/en/latest/conventions.html). All were run from
/// Flathub on Ubuntu 26.04, on 2026-12-24.
const FLATPAKS: &[Browser] = &[
    Browser {
        name: "Chrome",
        apps: &["com.google.Chrome"],
        data_dir: "com.google.Chrome/config/google-chrome",
    },
    Browser {
        name: "Brave",
        apps: &["com.brave.Browser"],
        data_dir: "com.brave.Browser/config/BraveSoftware/Brave-Browser",
    },
    Browser {
        name: "Edge",
        apps: &["com.microsoft.Edge"],
        data_dir: "com.microsoft.Edge/config/microsoft-edge",
    },
    Browser {
        name: "Vivaldi",
        apps: &["com.vivaldi.Vivaldi"],
        data_dir: "com.vivaldi.Vivaldi/config/vivaldi",
    },
    Browser {
        name: "Chromium",
        apps: &["org.chromium.Chromium"],
        data_dir: "org.chromium.Chromium/config/chromium",
    },
];

/// How to start the browser at `app` with `flags` saying which window.
pub fn target(app: &str, flags: &[&str]) -> Target {
    let (program, args) = (app.into(), owned(flags));
    Target::Run { program, args }
}

/// How to start the Flatpak browser whose exported command is `app`.
fn flatpak_target(app: &str, flags: &[&str]) -> Target {
    let (exported, args) = (app.into(), owned(flags));
    Target::Flatpak { exported, args }
}

fn owned(flags: &[&str]) -> Vec<String> {
    flags.iter().map(|&flag| flag.into()).collect()
}

/// The choices of the browsers that have a command of their own in
/// `applications`, where packages put them.
pub fn packaged_choices(applications: &Path, app_data: &Path) -> Vec<Choice> {
    let packaged = |b: &&Browser| {
        b.find_in(applications)
            .is_some_and(|app| !starts_a_snap(&app))
    };
    let choices = |b| super::choices(slice::from_ref(b), applications, app_data);
    BROWSERS.iter().filter(packaged).flat_map(choices).collect()
}

/// Whether the command at `app` is a script that runs a snap, which has rows
/// of its own. Ubuntu's chromium-browser package is only that, and says so in
/// its first lines.
fn starts_a_snap(app: &Path) -> bool {
    let mut start = Vec::new();
    let read = File::open(app).and_then(|file| file.take(1024).read_to_end(&mut start));
    read.is_ok() && String::from_utf8_lossy(&start).contains("/snap/bin/")
}

/// The choices of `browsers` installed some other `way` than as a package,
/// such as "snap". Their ids start with it: one browser installed two ways
/// then has rows that are told apart, and a packaged one keeps the ids that
/// saved orders already hold.
pub fn choices_installed_as(
    way: &str,
    browsers: &[Browser],
    applications: &Path,
    app_data: &Path,
) -> Vec<Choice> {
    marked(way, super::choices(browsers, applications, app_data))
}

/// The choices of the Flatpak browsers installed for everyone, with commands
/// in `system`, and of those installed for this user, in `user`. One installed
/// both ways is the user's: Flatpak starts that one whichever is asked for,
/// and both share one folder of profiles. Their commands are then the same;
/// those of a stable and a beta version are not.
pub fn flatpak_choices(system: &Path, user: &Path, app_data: &Path) -> Vec<Choice> {
    let mut choices = flatpaks_in(system, "flatpak", app_data);
    choices.retain(|choice| {
        let app = Path::new(&choice.app);
        let users = app.file_name().map(|command| user.join(command));
        !users.is_some_and(|users| have_same_text(app, &users))
    });
    choices.extend(flatpaks_in(user, "user flatpak", app_data));
    choices
}

fn have_same_text(one: &Path, other: &Path) -> bool {
    let [one, other] = [one, other].map(|file| fs::read(file).ok());
    one.is_some() && one == other
}

/// The choices of the Flatpak browsers that have a command in `exports`,
/// with ids that start with `way` as in `choices_installed_as`.
fn flatpaks_in(exports: &Path, way: &str, app_data: &Path) -> Vec<Choice> {
    let found = super::choices_started_by(flatpak_target, FLATPAKS, exports, app_data);
    marked(way, found)
}

/// `choices` with ids that start with the `way` their browser was installed.
fn marked(way: &str, mut choices: Vec<Choice>) -> Vec<Choice> {
    for choice in &mut choices {
        choice.id = format!("{way} {}", choice.id);
    }
    choices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_the_profile_with_the_browser_itself() {
        let app = "/usr/bin/google-chrome-stable";
        let expected = Target::Run {
            program: app.into(),
            args: vec!["--profile-directory=Profile 1".into()],
        };
        assert_eq!(target(app, &["--profile-directory=Profile 1"]), expected);
    }

    #[test]
    fn names_among_the_packages_every_browser_it_finds() {
        let packaged = |browser: &Browser| BROWSERS.iter().any(|b| b.name == browser.name);
        assert!(SNAPS.iter().chain(FLATPAKS).all(packaged));
    }
}
