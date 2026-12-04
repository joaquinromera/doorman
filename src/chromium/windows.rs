//! Where Windows keeps Chromium-family browsers and how it opens a profile.
// shortcut: regular installs only, add Store packages when asked for.

use super::Browser;
use crate::choice::Target;

pub const BROWSERS: &[Browser] = &[
    Browser {
        name: "Chrome",
        app: r"Google\Chrome\Application\chrome.exe",
        data_dir: r"Google\Chrome\User Data",
    },
    Browser {
        name: "Brave",
        app: r"BraveSoftware\Brave-Browser\Application\brave.exe",
        data_dir: r"BraveSoftware\Brave-Browser\User Data",
    },
    Browser {
        name: "Edge",
        app: r"Microsoft\Edge\Application\msedge.exe",
        data_dir: r"Microsoft\Edge\User Data",
    },
    Browser {
        name: "Vivaldi",
        app: r"Vivaldi\Application\vivaldi.exe",
        data_dir: r"Vivaldi\User Data",
    },
    Browser {
        name: "Chromium",
        app: r"Chromium\Application\chrome.exe",
        data_dir: r"Chromium\User Data",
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
        let app = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
        let expected = Target::Run {
            program: app.into(),
            args: vec!["--profile-directory=Profile 1".into()],
        };
        assert_eq!(target(app, &["--profile-directory=Profile 1"]), expected);
    }
}
