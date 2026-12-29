#!/bin/sh
# Run the tests and fail when a line goes untested. Needs cargo-llvm-cov.
# tests/latency.rs is left out: its budgets are for uninstrumented builds, so
# CI runs it on its own in release.
set -eu
cd "$(dirname "$0")/.."
report=target/coverage.lcov
set -- --lcov --output-path "$report" \
    --lib --bins --test chromium_discovery --test discovery_on_this_machine \
    --test discovery_in_an_empty_home \
    --test binary --test save_order --test xdg_folders \
    --test linux_discovery --test row_ids --test windows_folders \
    --test drawing
case "$(uname)" in
Darwin)
    # shortcut: the AppKit panel and Safari's menu need a logged-in Mac with
    # permissions, so they are not measured; drop from here as tests cover them.
    skipped='src/(macos/|main\.rs|safari_menu\.rs|timing\.rs)'
    cargo llvm-cov "$@" --ignore-filename-regex "$skipped"
    ;;
Linux) scripts/headless.sh cargo llvm-cov "$@" ;;
# Windows, under Git Bash. The picker's tests need a desktop someone is logged
# on to, as CI has; over SSH there is none.
*) cargo llvm-cov "$@" ;;
esac

# Judged line by line: cargo-llvm-cov's own summary counts a line as missed
# when the test and plain builds of the library each run only part of it.
grep -q '^DA:' "$report" || { echo "no coverage was recorded" >&2; exit 1; }
awk -F'[:,]' '
    # The whole rest of the line: a path on Windows starts C:.
    /^SF:/ { file = substr($0, 4) }
    /^DA:/ && $3 == 0 { print "untested: " file ":" $2; missed = 1 }
    END { if (!missed) print "every measured line is tested"; exit missed }
' "$report"
