//! Safari profiles. Safari has no launch option for a profile, so the
//! picker reads its File > New Window submenu through the Accessibility API
//! and clicks it through System Events.

use crate::{
    choice::{Choice, Picture, Target},
    safari_menu,
};
use std::{collections::HashMap, process::Command};

const SAFARI_APP: &str = "/Applications/Safari.app";

// Menus by position, not title, so other languages work: bar item 3 is File.
const OPEN_IN_PROFILE: &str = r#"
on run argv
    tell application "Safari"
        activate
        set idsBefore to id of every window
    end tell
    tell application "System Events" to tell process "Safari"
        click menu item ((item 1 of argv) as integer) of menu 1 of menu item 1 of menu 1 of menu bar item 3 of menu bar 1
    end tell
    -- Find the new window by id: Safari does not always put it first, and
    -- an existing window must never be navigated away.
    tell application "Safari"
        repeat 50 times
            repeat with w in windows
                if idsBefore does not contain (id of w) then
                    set URL of current tab of w to item 2 of argv
                    return
                end if
            end repeat
            delay 0.05
        end repeat
    end tell
end run"#;

/// One choice per Safari profile, showing its symbol from `symbols` (by
/// profile title), or a plain Safari choice when Safari has no profiles or
/// is not running.
// shortcut: profiles show only while Safari runs, cache them if that bothers.
pub fn choices(symbols: &HashMap<String, String>) -> Vec<Choice> {
    choices_for(&safari_menu::profile_items(), symbols)
}

/// One choice per entry of Safari's menu `items`, or plain Safari for none.
fn choices_for(items: &[String], symbols: &HashMap<String, String>) -> Vec<Choice> {
    if items.is_empty() {
        return vec![plain_choice()];
    }
    items
        .iter()
        .enumerate()
        .map(|(i, item)| profile_choice(i + 1, item, symbols))
        .collect()
}

/// The command that opens `url` in a new window of the profile at `index`
/// in the submenu.
pub fn open_in_profile_command(index: usize, url: &str) -> Command {
    // The URL goes in as an argument, never into the script text.
    let mut osascript = Command::new("/usr/bin/osascript");
    osascript.args(["-e", OPEN_IN_PROFILE, &index.to_string(), url]);
    osascript
}

fn plain_choice() -> Choice {
    let args = ["-b", "com.apple.Safari"].map(String::from).to_vec();
    Choice {
        browser: "Safari".into(),
        profile: None,
        app: SAFARI_APP.into(),
        picture: None,
        target: Target::Run {
            program: "/usr/bin/open".into(),
            args,
        },
    }
}

fn profile_choice(index: usize, menu_item: &str, symbols: &HashMap<String, String>) -> Choice {
    let name = profile_name(menu_item);
    let symbol = symbol_of(index, name, symbols).cloned();
    Choice {
        browser: "Safari".into(),
        profile: Some(name.into()),
        app: SAFARI_APP.into(),
        picture: symbol.map(Picture::Symbol),
        target: Target::SafariProfile(index),
    }
}

/// The symbol of the profile at `index` in the menu. The default profile
/// comes first there and has no title in the database.
fn symbol_of<'a>(
    index: usize,
    name: &str,
    symbols: &'a HashMap<String, String>,
) -> Option<&'a String> {
    let default = || symbols.get("").filter(|_| index == 1);
    symbols.get(name).or_else(default)
}

/// "New Work Window" becomes "Work"; other titles, such as other languages,
/// stay whole.
fn profile_name(menu_item: &str) -> &str {
    let name = menu_item
        .strip_prefix("New ")
        .and_then(|s| s.strip_suffix(" Window"));
    name.unwrap_or(menu_item)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_plain_safari_without_profiles_and_each_profile_with_them() {
        let titles = |items: &[&str]| {
            let items: Vec<_> = items.iter().map(|&i| i.into()).collect();
            let choices = choices_for(&items, &HashMap::new());
            choices
                .iter()
                .map(|c| c.title().to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(titles(&[]), ["Safari"]);
        assert_eq!(
            titles(&["New Work Window", "New Me Window"]),
            ["Work", "Me"]
        );
    }

    #[test]
    fn names_the_profile_from_its_menu_item() {
        assert_eq!(profile_name("New Side Project Window"), "Side Project");
        assert_eq!(
            profile_name("Nueva ventana Trabajo"),
            "Nueva ventana Trabajo"
        );
    }

    #[test]
    fn remembers_the_menu_position_to_click() {
        let choice = profile_choice(2, "New Neo Window", &HashMap::new());
        assert_eq!(choice.title(), "Neo");
        assert_eq!(choice.target, Target::SafariProfile(2));
    }

    #[test]
    fn shows_each_profile_symbol_and_the_untitled_one_on_the_default_profile() {
        let symbols = [("", "person.fill"), ("Music", "guitars.fill")];
        let symbols = symbols.map(|(t, s)| (t.into(), s.into())).into();
        let picture = |index, item| profile_choice(index, item, &symbols).picture;
        let symbol = |name: &str| Some(Picture::Symbol(name.into()));
        assert_eq!(picture(1, "New Personal Window"), symbol("person.fill"));
        assert_eq!(picture(2, "New Music Window"), symbol("guitars.fill"));
        assert_eq!(picture(3, "New Side Project Window"), None);
    }
}
