//! Opens a link in a new Safari window of a profile, or in a private one.
//! Safari has no launch option for either, so this clicks its menu through
//! System Events.

use std::process::Command;

// Menus by position, not title, so other languages work: bar item 3 is File.
// The private window item is found by its shortcut, Shift-Command-N.
// shortcut: a private window is recognised by its English title only, so in
// other languages it opens empty; add titles as people ask.
const OPEN_IN_NEW_WINDOW: &str = r#"
on run argv
    set {wanted, itemName, pageAddress} to argv
    set wasRunning to application "Safari" is running
    if not wasRunning then
        comeForward()
        waitForStartup()
    end if
    tell application "Safari" to set idsBefore to id of every window
    if wanted is "private" then
        clickPrivateWindow()
    else
        clickProfileWindow(itemName)
    end if
    -- Find the new window by id: Safari does not always put it first, and
    -- an existing window must never be navigated away.
    tell application "Safari"
        repeat 50 times
            repeat with w in windows
                -- Read once: w is a place in the list, which reorders.
                set newId to id of w
                if idsBefore does not contain newId then
                    -- Only now: brought forward without a window, Safari
                    -- would open a blank one. System Events also needs it
                    -- in front to see a private window.
                    my comeForward()
                    -- A private link must never reach a normal window.
                    if wanted is not "private" or ((index of window id newId) is 1 and my frontIsPrivate()) then
                        if not wasRunning then my closeStartupWindow(idsBefore)
                        my showInWindow(newId, pageAddress)
                        return
                    end if
                end if
            end repeat
            delay 0.05
        end repeat
    end tell
    error "Safari opened no window for the link"
end run

-- Not "activate": while a terminal holds secure keyboard entry macOS refuses
-- it, and the script would wait two seconds for nothing.
on comeForward()
    do shell script "/usr/bin/open -b com.apple.Safari"
end comeForward

-- Safari opens a window of its own when it starts; close it if it is blank.
-- shortcut: so is a single restored window left on a blank tab, which History
-- can reopen; tell the two apart if that bites.
on closeStartupWindow(windowIds)
    if (count of windowIds) is not 1 then return
    set startupId to contents of item 1 of windowIds
    tell application "Safari"
        if URL of current tab of window id startupId is missing value then
            close window id startupId
        end if
    end tell
end closeStartupWindow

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

on clickProfileWindow(itemName)
    tell application "System Events" to tell process "Safari"
        click menu item itemName of menu 1 of menu item 1 of menu 1 of menu bar item 3 of menu bar 1
    end tell
end clickProfileWindow

on clickPrivateWindow()
    tell application "System Events" to tell process "Safari"
        repeat with entry in menu items of menu 1 of menu bar item 3 of menu bar 1
            if (value of attribute "AXMenuItemCmdChar" of entry) is "N" and (value of attribute "AXMenuItemCmdModifiers" of entry) is 1 then
                click entry
                return
            end if
        end repeat
    end tell
    error "Safari has no private window menu item"
end clickPrivateWindow

on frontIsPrivate()
    try
        tell application "System Events" to tell process "Safari"
            return (value of attribute "AXTitle" of window 1) ends with ", Private Browsing"
        end tell
    on error
        -- System Events lags behind a Safari only just brought forward.
        return false
    end try
end frontIsPrivate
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
    osascript
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Stdio;

    fn arguments(command: &Command) -> Vec<String> {
        let args = command.get_args().skip(2);
        args.map(|a| a.to_string_lossy().into()).collect()
    }

    #[test]
    fn passes_the_window_wanted_and_the_url_as_arguments() {
        let profile = in_profile_command("New Work Window", "https://x.y");
        assert_eq!(
            arguments(&profile),
            ["profile", "New Work Window", "https://x.y"]
        );
        let private = in_private_command("https://x.y");
        assert_eq!(arguments(&private), ["private", "", "https://x.y"]);
    }

    #[test]
    fn brings_safari_forward_without_waiting_on_activate() {
        assert!(!OPEN_IN_NEW_WINDOW.contains("to activate"));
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
