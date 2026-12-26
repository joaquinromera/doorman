# Testing

What checks Doorman, and what to do when a check fails. How to build it
and send a change is in [CONTRIBUTING.md](CONTRIBUTING.md).

```sh
cargo test                       # unit, property, integration, latency, memory
scripts/coverage.sh              # fails on untested lines; cargo-llvm-cov
scripts/mutants.sh               # fails on unchecked code; cargo-mutants
# Linux only
scripts/start-under-load.sh      # fails when a start hangs; weston, gdbus
scripts/bundle-deb.sh && scripts/headless.sh scripts/check-deb.sh  # the .deb
# macOS only
scripts/bundle-macos.sh && scripts/bench-launch.py
scripts/bundle-dmg.sh && scripts/check-dmg.sh  # the .dmg
```

On Linux the window tests need a display: `scripts/headless.sh cargo test`
gives them a hidden one, using weston. On Windows, run the scripts from Git
Bash, as CI does, and from the desktop: over SSH no window ever shows.

## Coverage

`scripts/coverage.sh` runs the tests and fails when a line goes untested.
CI requires every measured line to be tested; the macOS panel and Safari's
menu are not measured.

## Latency

`tests/latency.rs` fails when a step on the click-to-panel path passes its
budget. CI runs it in release, apart from coverage, which would slow it
down. It also times picking Chrome until it asks for the page, headless,
and fails past 3 s: `cargo test --release --test open_latency -- --ignored`.

The first search for browsers is timed in nine new processes, and their
median is held to the budget: CI's Macs now and then hold one search up for
longer than that. All nine are printed, so a spike still shows.

`scripts/bench-launch.py` opens links the way a click does and prints each
startup step, then median, p90 and worst click to panel; it fails when the
median passes `--budget-ms`, 300 by default. Each run pops the panel up and
takes keyboard focus for a moment. Move any `rules.json` away first: a
matching rule skips the panel, and the bench waits for it. CI does not run
it.

## Starts that hang

`scripts/start-under-load.sh` starts the app 600 times on Linux, four at
once and with a loop spinning on every processor, and fails when a start
does not have its picker up within half a minute. CI runs it, in about
40 seconds.

A start hangs when two threads each wait for what the other holds, and
whether they do depends on how they happen to be scheduled. One start,
or one test, passes nearly every time, so a test cannot check this. The
load stretches the moment in which it goes wrong, and the number of
starts does the rest: before `src/linux/input_method.rs`, 1 to 4 starts
in a hundred hung this way on CI, and none in hundreds on a quiet
machine. 600 starts let a hang that one in a hundred has slip through
one run in 400.

Each start is `scripts/picker-comes-up.sh`: it starts the app with a
link, then starts it again with another. The second start hands its link
to the first and leaves, which it can only do once the first has shown
its picker and listens again.

When it fails, it has named the starts that hung. To see where one is
stuck, start the app under the same load until one hangs and print every
thread's stack: `sudo gdb -p <pid> -batch -ex 'thread apply all bt'`. Two
threads that wait for each other show there, one in
`g_once_init_enter` and one in a lock, with what each was doing below.
A hang of this kind also shows as tests that time out under
`scripts/mutants.sh`: the picker's tests build the same window.

It only finds a hang the machine it runs on can have. The one it was
written for takes IBus as the input method, no GVfs and a theme built
into GTK. CI has all three; a desktop with GVfs never hangs this way,
and neither does this check there.

## Allocations

`tests/allocations.rs` counts how often looking for a rule and finding
Chrome's profiles ask for memory, and for how much, and fails outside a
budget. A clock gives another time on every run, so the latency budgets
have to be loose; the count stays the same, so the most a step may ask for
sits about a fifth over it. Parsing `Local State` again for each profile
makes over six times as many requests and fails here, yet passes the
latency budget. CI runs it on the three systems.

When a step asks for too much, look for work the change repeats for each
rule or profile: a copy, a parse, a text folded again. If the work is
needed, raise the budget in the same commit and say what it buys.

A budget has a least too, about a tenth under what the step takes. A step
that asks for less either no longer does its work, as when the parser
stops taking the made-up rules and none is looked at, or got cheaper. Fix
the made-up files in `tests/steps/`, or lower both ends of the budget in
the same commit: left where it was, it lets the saving be lost again
unnoticed.

The requests are the same on any machine of one system. The bytes also
follow the length of the temp folder's path, 331 for each character when
finding the profiles on macOS, so a `TMPDIR` over 50 characters longer
than usual fails the budget with nothing changed. Time spent without
asking for memory, such as reading files or waiting for Safari, does not
show here, and neither does memory the system's own libraries ask for.

`cargo test --test allocations -- --nocapture` prints the counts.

## Counts

A budget cannot see a slow creep below it, so CI also compares counts with
the last release:

- requests for memory and bytes, as `tests/allocations.rs` counts them, on
  the three systems; over 5% more fails;
- CPU instructions, counted by Callgrind on Linux; over 2% more fails.
  They show slower code that asks for no more memory. This build is made in
  one codegen unit, unlike the one that ships: where the compiler splits the
  code moves the counts by a percent or two.

On one machine both come out the same on every run. Between machines they
do not: the bytes and the instructions follow the length of the temp
folder's path, the instructions by up to 2% for one character, and the
folder a build is in moves the instructions by up to 0.1%. So the release
is counted again each time, on the same machine, with today's tests and
compiler, and a new Rust version changes both sides. What cargo builds of
the release itself and its dependencies is the same each time, so CI
keeps it between runs, for one compiler and in the same folder, and
builds only today's tests against it.

`compare` also fails when a step has no count from the release: left to
pass, it would compare nothing until the next one. Either today's tests no
longer build against the release, or a step fails its own check there; the
`count` job shows the error. Make the steps in `tests/steps/` work with
both, as `Answer` in `rules.rs` does. A step the release cannot do has to
build and pass there too, doing nothing, or no step gets a count. Mark it
as new with a line in `tests/counts-accepted.csv` that has the release, the
step and why, and no numbers: it is then not compared.

The release stays put as changes are merged: small rises add up until they
show. Neither count sees time spent reading files, waiting or starting a
process. To run it here:

```sh
scripts/count-allocations.sh v0.3.0 > target/before.csv
scripts/count-allocations.sh > target/now.csv
scripts/compare-counts.py allocations v0.3.0 target/before.csv target/now.csv
```

Count both with the same compiler: each line ends with its version, and
the comparison refuses two files that differ in it, such as a `before.csv`
kept from before an update. For instructions, put `instructions` in place
of `allocations`; it needs Linux and valgrind. `callgrind_annotate` then
shows where they go, from the files in `target/callgrind/`.

If a rise is worth it, add a line to `tests/counts-accepted.csv` with the
release, the step as the table names it, how much more to let through, and
why. Lines for older releases no longer count.

Each merge to `main` adds its counts to `allocations.csv` and
`instructions.csv` on the `measurements` branch, to see where a step has
been heading:
`git fetch origin measurements && git show FETCH_HEAD:instructions.csv`.
A line says which compiler it was counted with, as a new one moves the
counts by itself. A system that could not be counted, as when GitHub finds
no runner for it, is added when its job is run again.

## Property tests

The tests in `properties` modules state what holds for any input, such as
"a saved order comes back however the rows are found", and proptest tries
each on 256 inputs it makes up, then shrinks a failure to the smallest
input that still fails. `PROPTEST_CASES=10000 cargo test` tries more.
Failing cases are kept in `proptest-regressions/` and tried first from
then on: commit them. When one fails, fix the code, or, if such input
never reaches it, leave it out of the generator and say why there.

## Mutation testing

`scripts/mutants.sh` changes the code in one small way at a time, such as
`<` into `<=` or a function returning an empty list, and runs the tests.
Coverage says a line ran; this says whether any test would notice it
going wrong. A change no test notices is a missed mutant, listed in
`mutants.out/missed.txt`. CI tries the mutants in the lines a pull
request changes, on macOS, Linux and Windows; `scripts/mutants.sh -j 4`
tries them all, in five to ten minutes. A pull request that only weakens
a test changes no line with mutants in it, so only the full run catches
that.

When a mutant is missed, write the test that would have failed. If the
mutant behaves exactly like the original, so that no test could tell
them apart, or only differs where the tests cannot run, such as X11 for
tests run under Wayland, add it to `exclude_re` in `.cargo/mutants.toml`
with the reason. The script leaves out the files the platform does not
build, and on macOS the panel and Safari's menu, as coverage does.

## By hand

Safari, and whether a window comes forward, have to be checked by hand,
with your terminal's secure keyboard entry on.

So does which window has the keyboard on Linux, since under weston none
ever has it. Give the app two links and pick a browser for the first, once
with that browser closed and once with it running. What you type next has to
go to the picker of the second link, and Escape has to close it:

```sh
target/debug/doorman https://a.example https://b.example
```

On macOS, so does the panel that follows a rule whose browser fails to open the
link: no test reaches the macOS app's own loop. Keep `open` from the app
and give it a link that a rule sends to a Chrome-family row. The panel has
to show, with the reason in the terminal:

```sh
sandbox-exec -p '(version 1) (allow default)
    (deny process-exec (literal "/usr/bin/open"))' \
    target/debug/doorman https://example.com
```
