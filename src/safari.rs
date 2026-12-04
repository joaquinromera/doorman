//! The rows Safari gets: one per profile, and a private window. Safari's
//! menu says which profiles there are; safari_open clicks it.

use crate::{
    accessibility,
    choice::{Choice, Picture, Target},
    safari_memory, safari_menu,
};
use std::{collections::HashMap, path::Path};

const SAFARI_APP: &str = "/Applications/Safari.app";
const ACCESSIBILITY_PANE: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

/// One choice per Safari profile, showing its symbol from `symbols` (by
/// profile title), or a plain Safari choice without profiles, then a private
/// window. The menu last read is kept in `memory` for when Safari is closed.
/// Without Accessibility, plain Safari and a row to allow it.
pub fn choices(symbols: &HashMap<String, String>, memory: &Path) -> Vec<Choice> {
    let menu = safari_memory::latest(safari_menu::profile_items(), memory);
    choices_for(accessibility::is_trusted(), menu.as_deref(), symbols)
}

/// The choices for the profile menu's `items`. Without a menu ever read,
/// only plain Safari. Profiles and a private window need Accessibility to
/// click, so without it they are left out.
fn choices_for(
    trusted: bool,
    items: Option<&[String]>,
    symbols: &HashMap<String, String>,
) -> Vec<Choice> {
    if !trusted {
        return vec![plain_choice(), allow_accessibility_choice()];
    }
    let Some(items) = items else {
        return vec![plain_choice()];
    };
    let profile = |(i, item): (usize, &String)| profile_choice(i + 1, item, symbols);
    let mut choices: Vec<_> = items.iter().enumerate().map(profile).collect();
    if choices.is_empty() {
        choices.push(plain_choice());
    }
    choices.push(private_choice());
    choices
}

fn allow_accessibility_choice() -> Choice {
    Choice {
        browser: "Safari".into(),
        profile: Some("Allow Accessibility for profiles".into()),
        app: SAFARI_APP.into(),
        picture: Some(Picture::Symbol("lock.fill".into())),
        target: Target::Settings(ACCESSIBILITY_PANE.into()),
    }
}

fn private_choice() -> Choice {
    Choice {
        browser: "Safari".into(),
        profile: Some("Private".into()),
        app: SAFARI_APP.into(),
        picture: Some(Picture::Initial(None)),
        target: Target::SafariPrivate,
    }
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
        target: Target::SafariProfile(menu_item.into()),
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
    fn offers_each_profile_or_plain_safari_then_a_private_window() {
        let titles = |items: Option<&[&str]>| {
            let items = items.map(|i| i.iter().map(|&i| i.into()).collect::<Vec<_>>());
            let choices = choices_for(true, items.as_deref(), &HashMap::new());
            let titles = choices.iter().map(|c| c.title().to_owned());
            titles.collect::<Vec<_>>()
        };
        assert_eq!(titles(None), ["Safari"]);
        assert_eq!(titles(Some(&[])), ["Safari", "Private"]);
        let two = ["New Work Window", "New Me Window"];
        assert_eq!(titles(Some(&two)), ["Work", "Me", "Private"]);
    }

    #[test]
    fn asks_for_accessibility_in_place_of_remembered_profiles() {
        let remembered = ["New Work Window".to_string()];
        let choices = choices_for(false, Some(&remembered), &HashMap::new());
        let titles: Vec<_> = choices.iter().map(Choice::title).collect();
        assert_eq!(titles, ["Safari", "Allow Accessibility for profiles"]);
        let pane = Target::Settings(ACCESSIBILITY_PANE.into());
        assert_eq!(choices[1].target, pane);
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
    fn remembers_the_menu_item_to_click() {
        let choice = profile_choice(2, "New Neo Window", &HashMap::new());
        assert_eq!(choice.title(), "Neo");
        let item = Target::SafariProfile("New Neo Window".into());
        assert_eq!(choice.target, item);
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
