//! A link waiting to be opened on Linux or Windows, with what was only
//! knowable as it arrived.

use crate::{choice::Choice, launch::NotOpened, rules};
use std::path::Path;

/// A link and whether the picker was asked for, noted when it arrived.
#[derive(Clone)]
pub struct Link {
    pub url: String,
    /// Alt was held, which asks for the picker whatever the rules say.
    asks_for_picker: bool,
    /// The last row that failed to open it, by the id of its choice, and why.
    pub failure: Option<(String, NotOpened)>,
}

impl Link {
    /// `url` arriving now, with Alt held or not.
    pub fn arriving(url: String, alt_is_held: bool) -> Self {
        Self {
            url,
            asks_for_picker: alt_is_held,
            failure: None,
        }
    }

    /// Have the picker ask from now on, and say that `row` failed and why.
    pub fn failed_with(&mut self, row: String, why: NotOpened) {
        self.asks_for_picker = true;
        self.failure = Some((row, why));
    }

    /// Open it as the rules in `file` say, with the row returned; `on_exit`
    /// then hears, from another thread, how the program started for it ended.
    /// None when the picker has to ask.
    pub fn open_by_rule<'a>(
        &self,
        file: &Path,
        choices: &'a [Choice],
        on_exit: impl FnOnce(Result<(), NotOpened>) + Send + 'static,
    ) -> Option<&'a Choice> {
        // No sender: neither Linux nor Windows says which app a link came from.
        let by_rule = || rules::open_by_rule_then(file, &self.url, None, choices, on_exit);
        (!self.asks_for_picker).then(by_rule).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launch::tests::{PROGRAM_THAT_EXITS, target};
    use std::{fs, io, path::PathBuf};

    /// A rules file that has the row "Works" open every link.
    fn rules() -> PathBuf {
        let file = std::env::temp_dir().join(format!("doorman-link-{}.json", std::process::id()));
        fs::write(&file, r#"[{"browser":"Works"}]"#).unwrap();
        file
    }

    fn works() -> Choice {
        Choice {
            browser: "Works".into(),
            profile: None,
            app: String::new(),
            picture: None,
            target: target(&[PROGRAM_THAT_EXITS]),
            id: "works".into(),
        }
    }

    #[test]
    fn rules_open_it_unless_the_picker_was_asked_for_or_a_row_failed() {
        let (file, choices) = (rules(), [works()]);
        let opened = |link: &Link| link.open_by_rule(&file, &choices, |_| ()).is_some();
        let mut link = Link::arriving("https://x.y".into(), false);
        assert!(opened(&link));
        assert!(!opened(&Link::arriving("https://x.y".into(), true)));
        let why = NotOpened::new("Works".into(), &io::Error::other("gone"));
        link.failed_with("works".into(), why.clone());
        assert!(!opened(&link));
        assert_eq!(link.failure, Some(("works".into(), why)));
        fs::remove_file(file).unwrap();
    }
}
