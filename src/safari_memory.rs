//! The Safari profile menu as last read, so profiles stay listed while
//! Safari is closed.

use std::{fs, path::Path};

/// The menu items `seen` now, saved in `file`, or those saved before when
/// Safari could not be read. None when it never was.
pub fn latest(seen: Option<Vec<String>>, file: &Path) -> Option<Vec<String>> {
    let saved = fs::read_to_string(file).ok();
    let Some(items) = seen else {
        return serde_json::from_str(&saved?).ok();
    };
    let json = serde_json::Value::from(items.clone()).to_string();
    if saved.as_ref() != Some(&json) {
        // Without the copy, the next link just lists plain Safari.
        let _ = file.parent().map(fs::create_dir_all);
        let _ = fs::write(file, json);
    }
    Some(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_last_menu_read_for_when_safari_cannot_be_read() {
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
}
