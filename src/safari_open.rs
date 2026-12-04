//! Opens a link in a new Safari window of a profile, or in a private one.
//! Safari has no launch option for either, so its menu has to be clicked:
//! the script calls Doorman back for that, see safari_request.

use std::process::Command;

const OPEN_IN_NEW_WINDOW: &str = r#"
on run argv
    set {wanted, itemName, pageAddress, helperPath} to argv
    set wasRunning to application "Safari" is running
    tell application "Safari" to activate
    if not wasRunning then waitForStartup()
    tell application "Safari" to set idsBefore to id of every window
    if wanted is "private" then
        askDoorman(helperPath, "--click-safari-private", "")
    else
        askDoorman(helperPath, "--click-safari-profile", itemName)
    end if
    -- Find the new window by id: Safari does not always put it first, and
    -- an existing window must never be navigated away.
    tell application "Safari"
        repeat 50 times
            repeat with w in windows
                if idsBefore does not contain (id of w) then
                    -- A private link must never reach a normal window.
                    if wanted is not "private" or ((index of w) is 1 and my askDoorman(helperPath, "--is-safari-front-private", "") is "yes") then
                        my showInWindow(id of w, pageAddress)
                        return
                    end if
                end if
            end repeat
            delay 0.05
        end repeat
    end tell
    error "Safari opened no window for the link"
end run

-- Safari ignores an address given to a window that is still opening, so give
-- it until the tab takes it. By id: a position can move to another window.
on showInWindow(windowId, pageAddress)
    tell application "Safari"
        repeat 25 times
            set shown to URL of current tab of window id windowId
            set URL of current tab of window id windowId to pageAddress
            delay 0.2
            if (URL of current tab of window id windowId) is not shown then return
        end repeat
    end tell
    error "Safari did not take the link"
end showInWindow

-- Windows Safari restores while starting would pass for the new one, so wait
-- until their number holds for a second.
on waitForStartup()
    set seen to -1
    set steady to 0
    repeat 80 times
        delay 0.1
        tell application "Safari" to set now to count of windows
        if now is seen and now > 0 then
            set steady to steady + 1
            if steady is 10 then return
        else
            set steady to 0
            set seen to now
        end if
    end repeat
end waitForStartup

-- Doorman has the Accessibility permission to click and read Safari. Never
-- call this from inside a tell block, which would send the command to its app.
on askDoorman(helperPath, requestFlag, itemName)
    set shellLine to quoted form of helperPath & " " & requestFlag
    return do shell script shellLine & " " & quoted form of itemName
end askDoorman
"#;

/// Opens `url` in a new window of the profile whose menu item is `item`.
pub fn in_profile_command(item: &str, url: &str) -> Command {
    command("profile", item, url)
}

/// Opens `url` in a new private window.
pub fn in_private_command(url: &str) -> Command {
    command("private", "", url)
}

fn command(kind: &str, item: &str, url: &str) -> Command {
    // Names and the URL go in as arguments, never into the script text.
    let mut osascript = Command::new("/usr/bin/osascript");
    osascript.args(["-e", OPEN_IN_NEW_WINDOW, kind, item, url]);
    // Doorman's own path, for the script to call it back.
    osascript.arg(std::env::current_exe().unwrap_or_default());
    osascript
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safari_request::{CLICK_PRIVATE, CLICK_PROFILE, IS_FRONT_PRIVATE};
    use std::process::Stdio;

    fn arguments(command: &Command) -> Vec<String> {
        let args = command.get_args().skip(2);
        args.map(|a| a.to_string_lossy().into()).collect()
    }

    #[test]
    fn passes_the_window_wanted_the_url_and_doorman_as_arguments() {
        let doorman = std::env::current_exe().unwrap();
        let doorman = doorman.to_str().unwrap();
        let profile = in_profile_command("New Work Window", "https://x.y");
        assert_eq!(
            arguments(&profile),
            ["profile", "New Work Window", "https://x.y", doorman]
        );
        let private = in_private_command("https://x.y");
        assert_eq!(arguments(&private), ["private", "", "https://x.y", doorman]);
    }

    #[test]
    fn calls_doorman_back_with_flags_it_knows() {
        for flag in [CLICK_PROFILE, CLICK_PRIVATE, IS_FRONT_PRIVATE] {
            assert!(OPEN_IN_NEW_WINDOW.contains(flag), "{flag}");
        }
    }

    #[test]
    fn is_a_script_that_compiles() {
        let compiled = Command::new("/usr/bin/osacompile")
            .args(["-o", "/dev/null", "-e", OPEN_IN_NEW_WINDOW])
            .stderr(Stdio::inherit())
            .status()
            .unwrap();
        assert!(compiled.success());
    }
}
