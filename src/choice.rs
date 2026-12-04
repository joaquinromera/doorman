//! What the picker offers: a browser, maybe in a profile, and how to open a
//! link with it.

/// One row in the picker, such as Chrome in the "Work" profile.
pub struct Choice {
    pub browser: String,
    pub profile: Option<String>,
    /// The browser's .app bundle on macOS, where its icon comes from; its
    /// executable on Linux.
    pub app: String,
    /// Shown in front of the browser icon when the profile has one.
    pub picture: Option<Picture>,
    pub target: Target,
    /// What tells the row apart from all others from one link to the next,
    /// even when two share a title.
    pub id: String,
}

/// What stands for a profile in its row.
#[derive(Debug, PartialEq)]
pub enum Picture {
    /// An image file, such as the profile's Google account photo.
    Photo(String),
    /// The profile's initial on a circle of this 0xAARRGGBB color, or of a
    /// neutral one.
    Initial(Option<u32>),
    /// An SF Symbol on a circle, as Safari shows its profiles.
    Symbol(String),
}

/// How a choice opens a link.
#[derive(Debug, PartialEq)]
pub enum Target {
    /// Run `program` with `args` followed by the URL.
    Run { program: String, args: Vec<String> },
    /// A new tab in Safari's front window whose name starts with
    /// `window_prefix`, or else a click on the entry `item` of its File > New
    /// Window submenu.
    #[cfg(target_os = "macos")]
    SafariProfile {
        item: String,
        window_prefix: Option<String>,
    },
    /// A new private Safari window.
    #[cfg(target_os = "macos")]
    SafariPrivate,
}

impl Choice {
    /// The big line of the row: the profile, or the browser without one.
    pub fn title(&self) -> &str {
        self.profile.as_deref().unwrap_or(&self.browser)
    }

    /// The small line under the title: the browser, when a profile is shown.
    pub fn subtitle(&self) -> &str {
        self.profile.as_ref().map_or("", |_| &self.browser)
    }

    /// Whether every word typed appears in the browser or profile name.
    pub fn matches(&self, query: &str) -> bool {
        let haystack = format!("{} {}", self.browser, self.title()).to_lowercase();
        let query = query.to_lowercase();
        query.split_whitespace().all(|word| haystack.contains(word))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chrome(profile: Option<&str>) -> Choice {
        let (browser, app) = ("Chrome".into(), "/Applications/Google Chrome.app".into());
        let profile = profile.map(String::from);
        Choice {
            browser,
            profile,
            app,
            picture: None,
            target: Target::Run {
                program: "browser".into(),
                args: vec![],
            },
            id: "Chrome".into(),
        }
    }

    #[test]
    fn titles_by_profile_and_falls_back_to_the_browser() {
        let (work, plain) = (chrome(Some("Work")), chrome(None));
        assert_eq!((work.title(), work.subtitle()), ("Work", "Chrome"));
        assert_eq!((plain.title(), plain.subtitle()), ("Chrome", ""));
    }

    #[test]
    fn matches_every_typed_word_in_any_order_and_case() {
        let work = chrome(Some("Acme Work"));
        assert!(work.matches(""));
        assert!(work.matches("work CHR"));
        assert!(!work.matches("safari"));
    }
}
