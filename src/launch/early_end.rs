//! Telling a browser that failed to start from one that runs until it is quit.

use super::NotOpened;
use std::{
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::Duration,
};

/// How long the program started for a link may take to fail. On Linux most
/// are scripts that start the browser, or `snap` or `flatpak`: without a
/// browser to start they end within a moment. One still running by then is
/// the browser, which ends when it is quit, whichever way.
const TIME_TO_FAIL: Duration = Duration::from_secs(3);

/// Why the program failed, if `told` says so soon enough. Waits until then.
pub fn failure_told(told: &Receiver<Result<(), NotOpened>>) -> Option<NotOpened> {
    failed_within(TIME_TO_FAIL, told)
}

fn failed_within(limit: Duration, told: &Receiver<Result<(), NotOpened>>) -> Option<NotOpened> {
    let ended = told.recv_timeout(limit);
    let still_runs = |_: RecvTimeoutError| Ok(());
    ended.unwrap_or_else(still_runs).err()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io, sync::mpsc};

    #[test]
    fn tells_a_failure_from_a_good_end_and_from_one_still_running() {
        let failure = NotOpened::new("Browser".into(), &io::Error::other("gone"));
        let (tell, told) = mpsc::channel();
        let soon = Duration::from_millis(1);
        assert_eq!(failed_within(soon, &told), None, "still runs");
        tell.send(Ok(())).unwrap();
        assert_eq!(failure_told(&told), None, "ended well");
        tell.send(Err(failure.clone())).unwrap();
        assert_eq!(failure_told(&told), Some(failure));
    }
}
