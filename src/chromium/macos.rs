//! Where macOS keeps Chromium-family browsers and how it opens a profile.

use super::Browser;
use crate::choice::Target;

pub const BROWSERS: &[Browser] = &[
    Browser {
        name: "Chrome",
        apps: &["Google Chrome.app"],
        data_dir: "Google/Chrome",
    },
    Browser {
        name: "Brave",
        apps: &["Brave Browser.app"],
        data_dir: "BraveSoftware/Brave-Browser",
    },
    Browser {
        name: "Edge",
        apps: &["Microsoft Edge.app"],
        data_dir: "Microsoft Edge",
    },
    Browser {
        name: "Vivaldi",
        apps: &["Vivaldi.app"],
        data_dir: "Vivaldi",
    },
    Browser {
        name: "Chromium",
        apps: &["Chromium.app"],
        data_dir: "Chromium",
    },
];

/// Starts the browser at $0 with the other arguments and brings it forward.
/// Fails only when the link went nowhere, not when the browser that has it
/// stays behind: the link would be asked about again and open twice.
// -n hands the arguments to a browser already running. The window alone stays
// behind while a terminal holds secure keyboard entry, but `open -a` is still
// let through. Before a cold start it would launch the browser bare.
const OPEN_IN_FRONT: &str = r#"
pgrep -qf "^$0/Contents/MacOS/" && /usr/bin/open -a "$0"
/usr/bin/open -na "$0" --args "$@" || exit
/usr/bin/open -a "$0" || :
"#;

/// How to start the browser at `app` with `flags` saying which window.
pub fn target(app: &str, flags: &[&str]) -> Target {
    let args = [&["-c", OPEN_IN_FRONT, app], flags].concat();
    Target::Run {
        program: "/bin/sh".into(),
        args: args.into_iter().map(String::from).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_the_browser_and_flags_as_arguments_of_the_script() {
        let app = "/Applications/Google Chrome.app";
        let args = ["-c", OPEN_IN_FRONT, app, "--profile-directory=Profile 1"];
        let expected = Target::Run {
            program: "/bin/sh".into(),
            args: args.map(String::from).to_vec(),
        };
        assert_eq!(target(app, &["--profile-directory=Profile 1"]), expected);
    }

    #[test]
    fn is_a_script_the_shell_can_read() {
        let check = std::process::Command::new("/bin/sh")
            .args(["-n", "-c", OPEN_IN_FRONT])
            .status();
        assert!(check.unwrap().success());
    }

    /// Whether the script ends well when `open` fails given `fails_with`
    /// as its first flag.
    fn ends_well_when_open_fails_with(fails_with: &str) -> bool {
        let stand_in = format!(r#"open() {{ [ "$1" != "{fails_with}" ]; }}"#);
        let script = OPEN_IN_FRONT.replace("/usr/bin/open", "open");
        let status = std::process::Command::new("/bin/sh")
            .args(["-c", &format!("{stand_in}\n{script}")])
            .args(["/nonexistent/Browser.app", "https://x.y"])
            .status();
        status.unwrap().success()
    }

    #[test]
    fn fails_only_when_the_browser_did_not_get_the_link() {
        assert!(ends_well_when_open_fails_with("nothing"));
        assert!(ends_well_when_open_fails_with("-a"));
        assert!(!ends_well_when_open_fails_with("-na"));
    }
}
