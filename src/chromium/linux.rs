//! Where Linux keeps Chromium-family browsers and how it opens a profile.
// shortcut: distro packages only, add Snap and Flatpak paths when asked for.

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
