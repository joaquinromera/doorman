//! Latency budgets: a link has to show the picker at once, so steps on that
//! path fail the build when they get slow. Discovery runs on this machine's
//! real browsers; the whole click-to-panel time is scripts/bench-launch.py's
//! job.

#[path = "steps/rules.rs"]
mod rules;
mod scratch;

use doorman::all_choices;
use scratch::Scratch;
use std::time::{Duration, Instant};

/// Discovery runs while AppKit starts up, about 60 ms; staying well under
/// that keeps it off the critical path.
const DISCOVERY_BUDGET: Duration = Duration::from_millis(30);
/// A rule is looked for when each link arrives, before its browser or the
/// panel, so it has to cost next to nothing.
const RULES_BUDGET: Duration = Duration::from_millis(5);

#[test]
fn discovery_finishes_within_its_budget() {
    // A link mostly finds Doorman closed, so the first search has to be quick
    // too, and it is the one that first asks other programs anything.
    let first = time(&mut || drop(all_choices()));
    println!("discovery at first: {first:?}");
    assert!(
        first < DISCOVERY_BUDGET,
        "discovery took {first:?} at first, budget {DISCOVERY_BUDGET:?}"
    );
    let median = median_of(15, || drop(all_choices()));
    println!("discovery median: {median:?}");
    assert!(
        median < DISCOVERY_BUDGET,
        "discovery took {median:?}, budget {DISCOVERY_BUDGET:?}"
    );
}

/// The step tests/allocations.rs counts, on the same made-up rules, more
/// than anyone writes. A file the parser refused would be looked through in
/// no time and pass here; there it fails, for asking for too little.
#[test]
fn looking_for_a_rule_finishes_within_its_budget() {
    let scratch = Scratch::new("latency-rules");
    let file = rules::write_rules(&scratch);
    let row = rules::row_the_rules_name();
    let median = median_of(15, || rules::look_for_a_rule(&file, &row));
    println!("rule lookup median: {median:?}");
    assert!(
        median < RULES_BUDGET,
        "{} took {median:?}, budget {RULES_BUDGET:?}",
        rules::RULES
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
