//! Where macOS keeps Chromium-family browsers and how it opens a profile.

use super::Browser;
use crate::choice::Target;

pub const BROWSERS: &[Browser] = &[
    Browser {
        name: "Chrome",
        app: "Google Chrome.app",
        data_dir: "Google/Chrome",
    },
    Browser {
        name: "Brave",
        app: "Brave Browser.app",
        data_dir: "BraveSoftware/Brave-Browser",
    },
    Browser {
        name: "Edge",
        app: "Microsoft Edge.app",
        data_dir: "Microsoft Edge",
    },
    Browser {
        name: "Vivaldi",
        app: "Vivaldi.app",
        data_dir: "Vivaldi",
    },
    Browser {
        name: "Chromium",
        app: "Chromium.app",
        data_dir: "Chromium",
    },
];

/// How to start the browser at `app` with `flags` saying which window.
pub fn target(app: &str, flags: &[&str]) -> Target {
    // -n hands the arguments to Chrome even when it is already running.
    let args = [&["-na", app, "--args"], flags].concat();
    Target::Run {
        program: "/usr/bin/open".into(),
        args: args.into_iter().map(String::from).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_the_profile_through_launch_services() {
        let app = "/Applications/Google Chrome.app";
        let args = ["-na", app, "--args", "--profile-directory=Profile 1"];
        let expected = Target::Run {
            program: "/usr/bin/open".into(),
            args: args.map(String::from).to_vec(),
        };
        assert_eq!(target(app, &["--profile-directory=Profile 1"]), expected);
    }
}
