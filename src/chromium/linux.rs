//! Where Linux keeps Chromium-family browsers and how it opens a profile.

use super::Browser;
use crate::choice::Target;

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
pub const FLATPAKS: &[Browser] = &[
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
    Target::Run {
        program: app.into(),
        args: flags.iter().map(|&f| f.into()).collect(),
    }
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
}
