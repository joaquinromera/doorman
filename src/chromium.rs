//! Chromium-family browsers and their profiles, read from each browser's
//! `Local State` file.

use crate::{
    choice::{Choice, Picture, Target},
    chromium_profile::{Profile, profiles},
};
use std::{fs, path::Path};

struct Browser {
    name: &'static str,
    /// The .app bundle's name in the Applications folder.
    bundle: &'static str,
    /// Folder under ~/Library/Application Support holding `Local State`.
    data_dir: &'static str,
}

const BROWSERS: &[Browser] = &[
    Browser {
        name: "Chrome",
        bundle: "Google Chrome.app",
        data_dir: "Google/Chrome",
    },
    Browser {
        name: "Brave",
        bundle: "Brave Browser.app",
        data_dir: "BraveSoftware/Brave-Browser",
    },
    Browser {
        name: "Edge",
        bundle: "Microsoft Edge.app",
        data_dir: "Microsoft Edge",
    },
    Browser {
        name: "Vivaldi",
        bundle: "Vivaldi.app",
        data_dir: "Vivaldi",
    },
    Browser {
        name: "Chromium",
        bundle: "Chromium.app",
        data_dir: "Chromium",
    },
];

/// One choice per profile of every Chromium-family browser installed in
/// `applications`, with profiles read from under `app_support`.
pub fn choices(applications: &Path, app_support: &Path) -> Vec<Choice> {
    let installed = BROWSERS.iter().map(|b| (b, applications.join(b.bundle)));
    let installed = installed.filter(|(_, app)| app.exists());
    let choices =
        installed.flat_map(|(b, app)| browser_choices(b, &app.to_string_lossy(), app_support));
    choices.collect()
}

fn browser_choices(browser: &Browser, app: &str, app_support: &Path) -> Vec<Choice> {
    let data_dir = app_support.join(browser.data_dir);
    let json = fs::read_to_string(data_dir.join("Local State")).unwrap_or_default();
    let profiles = profiles(&json).into_iter();
    let choice = |p: Profile| profile_choice(browser.name, app, p.picture(&data_dir), p);
    profiles.map(choice).collect()
}

fn profile_choice(browser: &str, app: &str, picture: Picture, profile: Profile) -> Choice {
    let directory = format!("--profile-directory={}", profile.dir);
    // -n hands the arguments to Chrome even when it is already running.
    let args = ["-na", app, "--args", &directory];
    Choice {
        browser: browser.into(),
        profile: Some(profile.name),
        app: app.into(),
        picture: Some(picture),
        target: Target::Run {
            program: "/usr/bin/open".into(),
            args: args.map(String::from).to_vec(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_the_profile_through_launch_services() {
        let app = "/Applications/Google Chrome.app";
        let choice = profile_choice(
            "Chrome",
            app,
            Picture::Initial(None),
            Profile {
                dir: "Profile 1".into(),
                name: "Work".into(),
                photo_file: None,
                avatar_file: None,
                color: None,
            },
        );
        assert_eq!(
            (choice.browser.as_str(), choice.title()),
            ("Chrome", "Work")
        );
        let args = ["-na", app, "--args", "--profile-directory=Profile 1"];
        let target = Target::Run {
            program: "/usr/bin/open".into(),
            args: args.map(String::from).to_vec(),
        };
        assert_eq!(choice.target, target);
    }
}
