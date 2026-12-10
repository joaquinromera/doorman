//! Latency budgets: a link has to show the picker at once, so steps on that
//! path fail the build when they get slow. They run on this machine's real
//! browsers; the whole click-to-panel time is scripts/bench-launch.py's job.

use doorman::all_choices;
use std::time::{Duration, Instant};

/// Discovery runs while AppKit starts up, about 60 ms; staying well under
/// that keeps it off the critical path.
const DISCOVERY_BUDGET: Duration = Duration::from_millis(30);

#[test]
fn discovery_finishes_within_its_budget() {
    let median = median_of(15, || drop(all_choices()));
    println!("discovery median: {median:?}");
    assert!(
        median < DISCOVERY_BUDGET,
        "discovery took {median:?}, budget {DISCOVERY_BUDGET:?}"
    );
}

fn median_of(runs: usize, mut step: impl FnMut()) -> Duration {
    let mut times: Vec<_> = (0..runs).map(|_| time(&mut step)).collect();
    times.sort();
    times[runs / 2]
}

fn time(step: &mut impl FnMut()) -> Duration {
    let started = Instant::now();
    step();
    started.elapsed()
}
