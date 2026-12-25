//! The rows of one browser that was found: its profiles, then its private
//! window and its guest mode.

use crate::{
    choice::{Choice, Picture, Target},
    chromium_profile::{LocalState, Profile},
};
use std::{fs, path::Path};

/// How to start the browser at a path with flags saying which window.
pub type TargetOf = fn(&str, &[&str]) -> Target;

/// A browser that was found, with what its rows have in common.
pub struct Installed<'a> {
    pub name: &'a str,
    pub app: &'a str,
    pub target: TargetOf,
}

impl Installed<'_> {
    /// One choice per profile in `data_dir`, then the two windows.
    pub fn choices(&self, data_dir: &Path) -> Vec<Choice> {
        let json = fs::read_to_string(data_dir.join("Local State")).unwrap_or_default();
        let local_state = LocalState::parse(&json);
        let profiles = local_state.profiles();
        let last_used = local_state.last_used_dir(&profiles);
        let windows = self.window_choices(last_used);
        let choice = |p: Profile| self.profile_choice(p.picture(data_dir), p);
        profiles.into_iter().map(choice).chain(windows).collect()
    }

    /// A private window, which keeps no history, and guest mode, which also
    /// leaves out the profile's bookmarks, extensions and settings.
    fn window_choices(&self, last_used: &str) -> [Choice; 2] {
        // Without a profile, a browser that was closed asks which one to use.
        let profile = profile_flag(last_used);
        let private = [profile.as_str(), private_flag(self.name)];
        [
            self.window_choice("Private", &private),
            self.window_choice("Guest", &["--guest"]),
        ]
    }

    fn profile_choice(&self, picture: Picture, profile: Profile) -> Choice {
        Choice {
            browser: self.name.into(),
            profile: Some(profile.name),
            app: self.app.into(),
            picture: Some(picture),
            target: (self.target)(self.app, &[&profile_flag(&profile.dir)]),
            // By folder: names can repeat, and change.
            id: format!("{} profile {}", self.name, profile.dir),
        }
    }

    /// A row for a kind of window that belongs to no profile in the list.
    fn window_choice(&self, title: &str, flags: &[&str]) -> Choice {
        Choice {
            browser: self.name.into(),
            profile: Some(title.into()),
            app: self.app.into(),
            picture: Some(Picture::Initial(None)),
            target: (self.target)(self.app, flags),
            id: format!("{} window {title}", self.name),
        }
    }
}

fn profile_flag(dir: &str) -> String {
    format!("--profile-directory={dir}")
}

fn private_flag(browser: &str) -> &'static str {
    match browser {
        "Edge" => "--inprivate",
        _ => "--incognito",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_each_browser_for_a_private_window_in_its_own_words() {
        assert_eq!(private_flag("Edge"), "--inprivate");
        assert_eq!(private_flag("Chrome"), "--incognito");
    }

    #[test]
    fn starts_every_row_the_way_it_was_told() {
        let target: TargetOf = |app, flags| Target::Run {
            program: format!("start {app}"),
            args: flags.iter().map(|&flag| flag.into()).collect(),
        };
        let (name, app) = ("Edge", "/apps/edge");
        // A browser that never ran has no folder yet, and one profile.
        let rows = Installed { name, app, target }.choices(Path::new("/nonexistent"));
        let ids: Vec<_> = rows.iter().map(|row| row.id.as_str()).collect();
        let expected = ["profile Default", "window Private", "window Guest"];
        assert_eq!(ids, expected.map(|row| format!("Edge {row}")));
        let profile = "--profile-directory=Default";
        assert_eq!(rows[0].target, target(app, &[profile]));
        assert_eq!(rows[1].target, target(app, &[profile, "--inprivate"]));
        assert_eq!(rows[2].target, target(app, &["--guest"]));
    }
}
