//! Where Windows keeps Chromium-family browsers and how it opens a profile.
// shortcut: installers from the browsers' own sites only; add Microsoft
// Store packages when someone asks for them.

use super::Browser;
use crate::choice::{Choice, Target};
use std::{
    path::{Path, PathBuf},
    slice,
};

/// Each browser's program under a folder of programs, and its data under
/// the local app data.
pub const BROWSERS: &[Browser] = &[
    Browser {
        name: "Chrome",
        apps: &[r"Google\Chrome\Application\chrome.exe"],
        data_dir: r"Google\Chrome\User Data",
    },
    Browser {
        name: "Brave",
        apps: &[r"BraveSoftware\Brave-Browser\Application\brave.exe"],
        data_dir: r"BraveSoftware\Brave-Browser\User Data",
    },
    Browser {
        name: "Edge",
        apps: &[r"Microsoft\Edge\Application\msedge.exe"],
        data_dir: r"Microsoft\Edge\User Data",
    },
    Browser {
        name: "Vivaldi",
        apps: &[r"Vivaldi\Application\vivaldi.exe"],
        data_dir: r"Vivaldi\User Data",
    },
    Browser {
        name: "Chromium",
        apps: &[r"Chromium\Application\chrome.exe"],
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

/// The choices of each of `browsers` installed in one of `folders`, taken
/// from the first that has it. A browser keeps the same profiles wherever
/// it is installed, so it gets one set of rows.
pub fn choices_in_first_of(
    browsers: &[Browser],
    folders: &[PathBuf],
    app_data: &Path,
) -> Vec<Choice> {
    let installed = |browser: &Browser| {
        let folder = folders.iter().find(|f| browser.find_in(f).is_some())?;
        Some(super::choices(slice::from_ref(browser), folder, app_data))
    };
    browsers.iter().filter_map(installed).flatten().collect()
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
