//! The Safari profile menu as last read. Safari may be closed, and reading it
//! takes a new process some 50 ms, so the rows are made from this.

use std::{fs, io, path::Path};

/// The menu items saved in `file`. None when the menu was never read.
pub fn recall(file: &Path) -> Option<Vec<String>> {
    serde_json::from_str(&fs::read_to_string(file).ok()?).ok()
}

/// Save `items` in `file`, whole or not at all: another link may be reading.
pub fn remember(items: &[String], file: &Path) {
    if recall(file).as_deref() != Some(items) {
        // Without the copy, the next link reads the menu again.
        let _ = save(items, file);
    }
}

fn save(items: &[String], file: &Path) -> io::Result<()> {
    file.parent().map_or(Ok(()), fs::create_dir_all)?;
    let partial = file.with_extension(format!("partial-{}", std::process::id()));
    fs::write(&partial, serde_json::Value::from(items).to_string())?;
    fs::rename(partial, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_last_menu_read_for_when_safari_cannot_be_read() {
        let dir = std::env::temp_dir().join(format!("doorman-memory-{}", std::process::id()));
        let file = dir.join("safari-profiles.json");
        assert_eq!(recall(&file), None);
        let items = vec!["New Work Window".to_string()];
        remember(&items, &file);
        assert_eq!(recall(&file), Some(items.clone()));
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "nothing left over");
        // The same menu again leaves the file alone.
        let saved = fs::File::options().write(true).open(&file).unwrap();
        saved.set_modified(std::time::UNIX_EPOCH).unwrap();
        remember(&items, &file);
        let modified = fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(modified, std::time::UNIX_EPOCH);
        remember(&[], &file);
        assert_eq!(recall(&file), Some(vec![]));
        fs::write(&file, "not json").unwrap();
        assert_eq!(recall(&file), None);
        fs::remove_dir_all(dir).unwrap();
    }

    /// What holds for any menu Safari shows.
    mod properties {
        use super::*;
        use proptest::prelude::*;
        use std::sync::atomic::{AtomicUsize, Ordering};

        /// A file in a folder of its own for each case.
        fn memory() -> std::path::PathBuf {
            static CASES: AtomicUsize = AtomicUsize::new(0);
            let case = CASES.fetch_add(1, Ordering::Relaxed);
            let dir = format!("doorman-memory-{}-{case}", std::process::id());
            std::env::temp_dir().join(dir).join("safari-profiles.json")
        }

        proptest! {
            /// A round trip: what is saved comes back, whatever it holds.
            #[test]
            fn remembers_any_menu_whatever_its_items_hold(
                items in prop::collection::vec("(?s).{0,8}", 0..5)
            ) {
                let file = memory();
                remember(&items, &file);
                prop_assert_eq!(recall(&file), Some(items));
                fs::remove_dir_all(file.parent().unwrap()).unwrap();
            }
        }
    }
}
