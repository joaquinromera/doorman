//! Opens a link in a Safari profile, as a tab of its window in front or else
//! in a new window, or in a new private window. Safari has no launch option
//! for a profile, so a new window comes from clicking its menu through
//! System Events.

use std::{env, path::Path, process::Command};

// Menus by position, not title, so other languages work: bar item 3 is File.
// The private window item is found by its shortcut, Shift-Command-N.
// shortcut: a private window is recognised by its English title only, so in
// other languages it opens empty; add titles as people ask.
const OPEN_LINK: &str = r#"
on run argv
    set {wanted, itemName, windowPrefix, pageAddress} to argv
    try
        openLink(wanted, itemName, windowPrefix, pageAddress)
    on error errorMessage number errorNumber
        -- The last chance to show why: Doorman only hears whether this
        -- script ended well.
        recoverFromFailure(wanted, pageAddress, errorMessage, errorNumber)
    end try
end run

-- A link that went nowhere ends the script with an error, and Doorman asks
-- again. A private one must never reach a normal window, and is only told by
-- number: the message can carry the private address.
on recoverFromFailure(wanted, pageAddress, errorMessage, errorNumber)
    if wanted is "private" then
        display notification "Error " & errorNumber with title "Doorman: no private window for the link"
        error "no private window for the link"
    end if
    try
        do shell script "/usr/bin/open -b com.apple.Safari " & quoted form of pageAddress
    on error
        display notification errorMessage with title "Doorman: could not open the link"
        error "Safari could not open the link"
    end try
    display notification errorMessage with title "Doorman: opened outside the profile"
end recoverFromFailure

on openLink(wanted, itemName, windowPrefix, pageAddress)
    set wasRunning to application "Safari" is running
    if windowPrefix is not "" and wasRunning then
        -- On any error the link still gets its new window below.
        try
            if openInProfileWindow(windowPrefix, pageAddress) then return
        end try
    end if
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
end openLink

-- Safari names a profile's window "<profile> — <page>", windows in front
-- first. All of them in one event: one per window adds up with many open.
-- Private windows don't carry the profile, so they stay out.
-- shortcut: one whose page title, or a tab group, starts with the very prefix
-- still matches; check its AXTitle through System Events if that bites.
on openInProfileWindow(windowPrefix, pageAddress)
    tell application "Safari"
        set {windowIds, windowNames} to {id, name} of every window
        repeat with i from 1 to count of windowIds
            set windowId to item i of windowIds
            if my startsWithPrefix(item i of windowNames, windowPrefix) then
                -- Again by id: the window could have closed or been renamed.
                if my startsWithPrefix(name of window id windowId, windowPrefix) then
                    tell window id windowId to set linkTab to make new tab at end of tabs with properties {URL:pageAddress}
                    my showTab(linkTab, windowId)
                    return true
                end if
            end if
        end repeat
    end tell
    return false
end openInProfileWindow

on startsWithPrefix(windowName, windowPrefix)
    considering case
        return windowName starts with windowPrefix
    end considering
end startsWithPrefix

-- The link is in by now, so a failure here must not open it a second time.
on showTab(linkTab, windowId)
    try
        tell application "Safari" to set current tab of window id windowId to linkTab
    end try
    try
        tell application "Safari"
            set miniaturized of window id windowId to false
            set index of window id windowId to 1
        end tell
        comeForward()
    end try
end showTab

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
-- The tab is held from the start: another link may add one to the window.
-- shortcut: a Safari that answers nothing for two minutes ends this with an
-- error and may still open the link later, a second time; shorten the wait
-- with "with timeout" if that bites.
on showInWindow(windowId, pageAddress)
    tell application "Safari"
        set linkTab to current tab of window id windowId
        repeat 25 times
            set shown to URL of linkTab
            -- Taken late, just after the last look. Not to be loaded again,
            -- nor to count as failed.
            if {pageAddress, pageAddress & "/"} contains shown then return
            set URL of linkTab to pageAddress
            delay 0.2
            if (URL of linkTab) is not shown then return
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

/// Opens `url` in a new tab of Safari's front window whose name starts with
/// `window_prefix`, or else in a new window from the menu item `item`.
pub fn in_profile_command(item: &str, window_prefix: Option<&str>, url: &str) -> Command {
    command("profile", item, window_prefix.unwrap_or(""), url)
}

/// Opens `url` in a new private window.
pub fn in_private_command(url: &str) -> Command {
    command("private", "", "", url)
}

fn command(kind: &str, item: &str, window_prefix: &str, url: &str) -> Command {
    let lock = env::temp_dir().join("doorman-safari.lock");
    let mut osascript = one_at_a_time("/usr/bin/osascript", &lock);
    // Names and the URL go in as arguments, never into the script text.
    osascript.args(["-e", OPEN_LINK, kind, item, window_prefix, url]);
    osascript
}

/// `program`, started once no other holds `lock`, in the order asked. Two
/// scripts at once each take the same new window for their own, and one of
/// the links is lost. The lock holds whichever Doorman started them, and
/// frees itself when the script dies.
fn one_at_a_time(program: &str, lock: &Path) -> Command {
    let mut locked = Command::new("/usr/bin/lockf");
    locked.arg("-k").arg(lock).arg(program);
    locked
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, process::Stdio};

    /// What the script is given, after the lock, osascript and the script.
    fn arguments(command: &Command) -> Vec<String> {
        let args = command.get_args().skip(5);
        args.map(|a| a.to_string_lossy().into()).collect()
    }

    #[test]
    fn runs_the_script_through_osascript_under_a_lock() {
        let command = in_private_command("https://x.y");
        let args: Vec<_> = command.get_args().take(4).collect();
        assert_eq!(command.get_program(), "/usr/bin/lockf");
        assert_eq!(args[0], "-k");
        assert_eq!(args[2..], ["/usr/bin/osascript", "-e"]);
    }

    #[test]
    fn lets_one_command_run_at_a_time() {
        const START_THEN_END: &str = r#"printf start >> "$0"; sleep 0.2; printf end >> "$0""#;
        let scratch = env::temp_dir().join(format!("doorman-lock-{}", std::process::id()));
        let (lock, log) = (
            scratch.with_extension("lock"),
            scratch.with_extension("log"),
        );
        let run = || {
            let mut shell = one_at_a_time("/bin/sh", &lock);
            shell
                .args(["-c", START_THEN_END])
                .arg(&log)
                .spawn()
                .unwrap()
        };
        let (mut first, mut second) = (run(), run());
        assert!(first.wait().unwrap().success() && second.wait().unwrap().success());
        assert_eq!(fs::read_to_string(&log).unwrap(), "startendstartend");
        fs::remove_file(lock).unwrap();
        fs::remove_file(log).unwrap();
    }

    #[test]
    fn passes_the_window_wanted_and_the_url_as_arguments() {
        let profile = in_profile_command("New Work Window", Some("Work — "), "https://x.y");
        assert_eq!(
            arguments(&profile),
            ["profile", "New Work Window", "Work — ", "https://x.y"]
        );
        let unnamed = in_profile_command("New Work Window", None, "https://x.y");
        assert_eq!(arguments(&unnamed)[2], "");
        let private = in_private_command("https://x.y");
        assert_eq!(arguments(&private), ["private", "", "", "https://x.y"]);
    }

    #[test]
    fn brings_safari_forward_without_waiting_on_activate() {
        assert!(!OPEN_LINK.contains("to activate"));
    }

    #[test]
    fn never_opens_a_failed_private_link_nor_shows_its_message() {
        let recovery = OPEN_LINK.split("on recoverFromFailure").nth(1).unwrap();
        let private = recovery.split("end if").next().unwrap();
        assert!(private.contains("display notification"));
        assert!(!private.contains("open ") && !private.contains("errorMessage with"));
    }

    /// Run the script's recovery of a link meant for a `wanted` window, with
    /// `opener` in place of what opens it in Safari. Whether it ended well,
    /// and all it printed, the headings of its notifications among it.
    fn recovered(wanted: &str, opener: &str) -> (bool, String) {
        let from = OPEN_LINK.find("on recoverFromFailure").unwrap();
        let end = "end recoverFromFailure";
        let to = OPEN_LINK.find(end).unwrap() + end.len();
        let notification = "display notification ";
        let handler = OPEN_LINK[from..to]
            .replace("/usr/bin/open -b com.apple.Safari", opener)
            .replace(&format!("{notification}errorMessage with title"), "log")
            .replace(
                &format!("{notification}\"Error \" & errorNumber with title"),
                "log",
            );
        assert!(!handler.contains(notification) && handler.contains(opener));
        let call = format!(r#"recoverFromFailure("{wanted}", "secret", "secret", 1)"#);
        let mut script = Command::new("/usr/bin/osascript");
        let ran = script.args(["-e", &handler, "-e", &call]).output().unwrap();
        (ran.status.success(), String::from_utf8(ran.stderr).unwrap())
    }

    #[test]
    fn ends_well_only_when_the_link_was_opened_after_all() {
        let (well, said) = recovered("profile", "/usr/bin/true");
        assert!(well && said.contains("opened outside the profile"));
        let (well, said) = recovered("profile", "/usr/bin/false");
        assert!(!well && said.contains("could not open the link"));
        let (well, said) = recovered("private", "/usr/bin/true");
        assert!(!well && said.contains("no private window"));
        assert!(!said.contains("secret"));
    }

    #[test]
    fn is_a_script_that_compiles() {
        let compiled = Command::new("/usr/bin/osacompile")
            .args(["-o", "/dev/null", "-e", OPEN_LINK])
            .stderr(Stdio::inherit())
            .status()
            .unwrap();
        assert!(compiled.success());
    }
}
