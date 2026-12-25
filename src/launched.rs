//! The browsers the macOS app just gave a link to. Each is about to come
//! forward, which takes the keyboard from a picker already up for the next
//! link.

use std::{
    path::Path,
    time::{Duration, Instant},
};

/// How long after it was given a link a browser may still come forward by
/// itself: one that was closed has to start first.
const TIME_TO_COME: Duration = Duration::from_secs(10);

/// How long it may go on doing so after the first time. The scripts that open
/// a link bring a browser forward more than once.
const TIME_TO_SETTLE: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Launched(Vec<Launch>);

struct Launch {
    /// The browser's .app bundle.
    app: String,
    given: Instant,
    came: Option<Instant>,
}

impl Launched {
    /// `app` was given a link at `now`.
    pub fn add(&mut self, app: &str, now: Instant) {
        self.0.retain(|launch| !is_same_app(&launch.app, app));
        let (app, given, came) = (app.into(), now, None);
        self.0.push(Launch { app, given, came });
    }

    /// Whether `app`, in front at `now`, came forward for its link. If not,
    /// the user went there.
    pub fn explains(&mut self, app: &str, now: Instant) -> bool {
        let given = |launch: &&mut Launch| is_same_app(&launch.app, app);
        let Some(launch) = self.0.iter_mut().find(given) else {
            return false;
        };
        let in_time = now - launch.given <= TIME_TO_COME;
        in_time && now - *launch.came.get_or_insert(now) <= TIME_TO_SETTLE
    }
}

/// By file name: the system gives Safari another folder than /Applications.
fn is_same_app(one: &str, other: &str) -> bool {
    Path::new(one).file_name() == Path::new(other).file_name()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHROME: &str = "/Applications/Google Chrome.app";

    /// Whether Chrome, given a link at each of `given`, explains being in front
    /// at each of `seen`. Times are in milliseconds.
    fn explained<const N: usize>(given: &[u64], seen: [u64; N]) -> [bool; N] {
        let (mut launched, zero) = (Launched::default(), Instant::now());
        let at = |ms| zero + Duration::from_millis(ms);
        given.iter().for_each(|&ms| launched.add(CHROME, at(ms)));
        seen.map(|ms| launched.explains(CHROME, at(ms)))
    }

    #[test]
    fn a_browser_may_come_forward_up_to_ten_seconds_after_its_link() {
        assert_eq!(explained(&[0], [10_000]), [true]);
        assert_eq!(explained(&[0], [10_001]), [false]);
    }

    #[test]
    fn once_it_came_it_does_so_for_one_second_more() {
        // Counted from the first time: those between do not prolong it.
        let seen = [2000, 2500, 3000, 3001];
        assert_eq!(explained(&[0], seen), [true, true, true, false]);
    }

    #[test]
    fn another_link_lets_it_come_forward_again() {
        let (mut launched, zero) = (Launched::default(), Instant::now());
        for start in [0, 5].map(|seconds| zero + Duration::from_secs(seconds)) {
            launched.add(CHROME, start);
            assert!(launched.explains(CHROME, start));
        }
    }

    #[test]
    fn an_app_given_no_link_is_where_the_user_went() {
        assert_eq!(explained(&[], [0]), [false]);
        let (mut launched, now) = (Launched::default(), Instant::now());
        launched.add(CHROME, now);
        assert!(!launched.explains("/Applications/Notes.app", now));
    }

    #[test]
    fn knows_an_app_by_its_name_wherever_it_is() {
        let (mut launched, now) = (Launched::default(), Instant::now());
        launched.add("/Applications/Safari.app", now);
        let moved = "/System/Cryptexes/App/System/Applications/Safari.app";
        assert!(launched.explains(moved, now));
    }
}
