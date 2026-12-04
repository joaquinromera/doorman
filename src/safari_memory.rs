//! The Safari profile menu as last read, so profiles stay listed while
//! Safari is closed.

use std::{collections::HashMap, fs, path::Path};

/// The menu items `seen` now, saved in `file`, or those saved before when
/// Safari could not be read, less those gone from `profiles`. None when it
/// never was.
pub fn latest(
    seen: Option<Vec<String>>,
    file: &Path,
    profiles: &HashMap<String, Option<String>>,
) -> Option<Vec<String>> {
    let saved = fs::read_to_string(file).ok();
    let Some(items) = seen else {
        let remembered = serde_json::from_str(&saved?).ok()?;
        return Some(still_listed(remembered, profiles));
    };
    let json = serde_json::Value::from(items.clone()).to_string();
    if saved.as_ref() != Some(&json) {
        // Without the copy, the next link just lists plain Safari.
        let _ = file.parent().map(fs::create_dir_all);
        let _ = fs::write(file, json);
    }
    Some(items)
}

/// The `items` whose profile is among `profiles`, by title, or all of them
/// when no profiles are known. The default profile, first in the menu, has no
/// title and is always kept.
// shortcut: a title found anywhere in an item keeps it, so a removed "Side
// Project" stays while "Side" exists; match whole names if menu wording is
// ever known in every language.
fn still_listed(items: Vec<String>, profiles: &HashMap<String, Option<String>>) -> Vec<String> {
    if profiles.is_empty() {
        return items;
    }
    let named = |item: &str| {
        let mut titles = profiles.keys().filter(|title| !title.is_empty());
        titles.any(|title| item.contains(title.as_str()))
    };
    let listed = |(i, item): &(usize, String)| *i == 0 || named(item);
    let kept = items.into_iter().enumerate().filter(listed);
    kept.map(|(_, item)| item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titled(titles: &[&str]) -> HashMap<String, Option<String>> {
        titles.iter().map(|&t| (t.into(), None)).collect()
    }

    #[test]
    fn keeps_the_last_menu_read_for_when_safari_cannot_be_read() {
        let latest = |seen, file: &Path| super::latest(seen, file, &HashMap::new());
        let dir = std::env::temp_dir().join(format!("doorman-memory-{}", std::process::id()));
        let file = dir.join("safari-profiles.json");
        assert_eq!(latest(None, &file), None);
        let items = vec!["New Work Window".to_string()];
        assert_eq!(latest(Some(items.clone()), &file), Some(items.clone()));
        assert_eq!(latest(None, &file), Some(items.clone()));
        // The same menu again leaves the file alone.
        let saved = fs::File::options().write(true).open(&file).unwrap();
        saved.set_modified(std::time::UNIX_EPOCH).unwrap();
        latest(Some(items), &file);
        let modified = fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(modified, std::time::UNIX_EPOCH);
        assert_eq!(latest(Some(vec![]), &file), Some(vec![]));
        assert_eq!(latest(None, &file), Some(vec![]));
        fs::write(&file, "not json").unwrap();
        assert_eq!(latest(None, &file), None);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn drops_remembered_profiles_no_longer_listed_only_when_safari_is_unread() {
        let dir = std::env::temp_dir().join(format!("doorman-stale-{}", std::process::id()));
        let file = dir.join("safari-profiles.json");
        let items = ["New Personal Window", "New Work Window", "New Music Window"];
        let items = items.map(String::from).to_vec();
        let profiles = titled(&["", "Music"]);
        let live = latest(Some(items.clone()), &file, &profiles);
        assert_eq!(live, Some(items.clone()));
        let closed = latest(None, &file, &profiles).unwrap();
        assert_eq!(closed, ["New Personal Window", "New Music Window"]);
        // The memory itself is left whole.
        assert_eq!(latest(None, &file, &HashMap::new()), Some(items));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn finds_profile_titles_in_menu_items_of_any_language() {
        let items = ["Nueva ventana Personal", "Nueva ventana Trabajo"];
        let items = items.map(String::from).to_vec();
        let profiles = titled(&["", "Trabajo"]);
        assert_eq!(still_listed(items.clone(), &profiles), items);
        assert_eq!(still_listed(items.clone(), &titled(&[""])), items[..1]);
    }
}
