#!/bin/sh
# Run the tests and fail when a line goes untested. Needs cargo-llvm-cov.
# tests/latency.rs is left out: its budgets are for uninstrumented builds on a
# real machine.
set -eu
cd "$(dirname "$0")/.."
report=target/coverage.lcov
set -- --lcov --output-path "$report" \
    --lib --bins --test chromium_discovery --test discovery_on_this_machine \
    --test binary
case "$(uname)" in
Darwin)
    # shortcut: the AppKit panel and Safari's menu need a logged-in Mac with
    # permissions, so they are not measured; drop from here as tests cover them.
    skipped='src/(macos/|main\.rs|safari_menu\.rs|timing\.rs)'
    cargo llvm-cov "$@" --ignore-filename-regex "$skipped"
    ;;
Linux) scripts/headless.sh cargo llvm-cov "$@" ;;
*) cargo llvm-cov "$@" ;;
esac

# Judged line by line: cargo-llvm-cov's own summary counts a line as missed
# when the test and plain builds of the library each run only part of it.
grep -q '^DA:' "$report" || { echo "no coverage was recorded" >&2; exit 1; }
awk -F'[:,]' '
    /^SF:/ { file = substr($0, 4) }
    /^DA:/ && $3 == 0 { print "untested: " file ":" $2; missed = 1 }
    END { if (!missed) print "every measured line is tested"; exit missed }
' "$report"
