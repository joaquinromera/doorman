#!/bin/sh
# Mutation testing: change the code in one small way at a time, such as < to
# <= or a function returning an empty list, and expect a test to fail. A
# change no test notices is code the tests run without checking. Needs
# cargo-mutants. Arguments go to it, such as --file src/order.rs or
# --in-diff changes.diff, with paths from the repository's root, where it
# runs. The results are in mutants.out/ there.
#
# cargo-mutants reads the source without compiling it, so it does not know
# which files this platform builds. Mutants in the others would build
# unchanged, pass every test and show as missed. Those are left out here;
# what holds everywhere is in .cargo/mutants.toml.
set -eu
cd "$(dirname "$0")/.."
case "$(uname)" in
Darwin)
    # shortcut: the AppKit panel and Safari's menu have no tests to catch
    # anything, as in scripts/coverage.sh; drop from here as tests cover them.
    # The link and early_end modules are for the other two, drawing for Linux.
    cargo mutants \
        -e 'src/**/linux/**' -e 'src/**/linux.rs' -e 'src/**/windows.rs' \
        -e 'src/macos/**' -e 'src/windows/**' -e src/main.rs \
        -e src/safari_menu.rs -e src/link.rs -e src/launch/early_end.rs \
        -e src/drawing.rs -e src/timing.rs "$@"
    ;;
Linux)
    # Neither Safari's modules nor timing are built here. main.rs holds the macOS
    # main, and the Linux one's only mutant does not build.
    scripts/headless.sh cargo mutants \
        -e 'src/macos/**' -e 'src/**/macos.rs' -e 'src/**/windows.rs' \
        -e 'src/windows/**' -e 'src/safari*.rs' -e src/main.rs \
        -e src/timing.rs "$@"
    ;;
*)
    # Windows, under Git Bash. main.rs holds the other systems' mains too.
    cargo mutants \
        -e 'src/macos/**' -e 'src/**/macos.rs' -e 'src/safari*.rs' \
        -e 'src/**/linux/**' -e 'src/**/linux.rs' -e 'src/**/unix.rs' \
        -e src/drawing.rs -e src/main.rs -e src/timing.rs "$@"
    ;;
esac
