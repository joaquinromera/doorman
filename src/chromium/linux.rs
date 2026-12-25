//! Where Linux keeps Chromium-family browsers and how it opens a profile.

use super::Browser;
use crate::choice::{Choice, Target};
use std::path::Path;

pub const BROWSERS: &[Browser] = &[
    Browser {
        name: "Chrome",
        app: "google-chrome-stable",
        data_dir: "google-chrome",
    },
    Browser {
        name: "Brave",
        app: "brave-browser",
        data_dir: "BraveSoftware/Brave-Browser",
    },
    Browser {
        name: "Edge",
        app: "microsoft-edge-stable",
        data_dir: "microsoft-edge",
    },
    Browser {
        name: "Vivaldi",
        app: "vivaldi-stable",
        data_dir: "vivaldi",
    },
    Browser {
        name: "Chromium",
        app: "chromium",
        data_dir: "chromium",
    },
];

/// Snaps, found in /snap/bin, with data under the home folder. Unverified:
/// neither has been run.
// shortcut: /snap/bin only; distros that mount snaps elsewhere need theirs.
pub const SNAPS: &[Browser] = &[
    // The folder the snap's launcher moves the data to: launcher/
    // chromium.launcher in git.launchpad.net/~chromium-team/chromium-browser/
    // +git/snap-from-source
    Browser {
        name: "Chromium",
        app: "chromium",
        data_dir: "snap/chromium/common/chromium",
    },
    // From forum reports and backup guides only.
    Browser {
        name: "Brave",
        app: "brave",
        data_dir: "snap/brave/current/.config/BraveSoftware/Brave-Browser",
    },
];

/// Flatpaks, found in an installation's exports/bin under their Flathub ID,
/// with data under ~/.var/app: Flatpak sets XDG_CONFIG_HOME to <id>/config
/// there (docs.flatpak.org/en/latest/conventions.html). Unverified: none has
/// been run.
const FLATPAKS: &[Browser] = &[
    Browser {
        name: "Chrome",
        app: "com.google.Chrome",
        data_dir: "com.google.Chrome/config/google-chrome",
    },
    Browser {
        name: "Brave",
        app: "com.brave.Browser",
        data_dir: "com.brave.Browser/config/BraveSoftware/Brave-Browser",
    },
    Browser {
        name: "Edge",
        app: "com.microsoft.Edge",
        data_dir: "com.microsoft.Edge/config/microsoft-edge",
    },
    Browser {
        name: "Vivaldi",
        app: "com.vivaldi.Vivaldi",
        data_dir: "com.vivaldi.Vivaldi/config/vivaldi",
    },
    Browser {
        name: "Chromium",
        app: "org.chromium.Chromium",
        data_dir: "org.chromium.Chromium/config/chromium",
    },
];

/// How to start the browser at `app` with `flags` saying which window.
pub fn target(app: &str, flags: &[&str]) -> Target {
    let (program, args) = (app.into(), owned(flags));
    Target::Run { program, args }
}

/// How to start the Flatpak browser whose exported command is `app`, which
/// Flatpak names after its ID. The command itself is not run: it leaves no
/// way to ask Flatpak for the file of a local link.
fn flatpak_target(app: &str, flags: &[&str]) -> Target {
    let id = Path::new(app).file_name().unwrap_or_default();
    let (id, args) = (id.to_string_lossy().into(), owned(flags));
    Target::Flatpak { id, args }
}

fn owned(flags: &[&str]) -> Vec<String> {
    flags.iter().map(|&flag| flag.into()).collect()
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

/// The choices of the Flatpak browsers that have a command in `exports`,
/// with ids that start with `way` as in `choices_installed_as`.
pub fn flatpak_choices(way: &str, exports: &Path, app_data: &Path) -> Vec<Choice> {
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
