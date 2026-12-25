//! Startup timestamps, for scripts/bench-launch.py on macOS, printed to stderr only
//! when DOORMAN_TIMING is set, so normal runs pay nothing for them.

use std::{
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};

/// Log that `step` just finished, with the wall clock in milliseconds.
pub fn mark(step: &str) {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    if *ENABLED.get_or_init(|| std::env::var_os("DOORMAN_TIMING").is_some()) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        eprintln!("doorman timing {:.1} {step}", now.as_secs_f64() * 1000.0);
    }
}
