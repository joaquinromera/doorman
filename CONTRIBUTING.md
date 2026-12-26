# Contributing

Issues and pull requests are welcome. What Doorman could do next, and the
open questions behind it, is in [ROADMAP.md](ROADMAP.md); known bugs are in
the issues.

## Build

Build and install from source as the install pages say, on
[macOS](docs/install-macos.md) or [Linux](docs/install-linux.md).
On Windows, `cargo run -- https://example.com` shows a picker. Nothing
installs it yet: put `target\release\doorman.exe` where it can stay and open
it, which registers it as a browser and opens Settings to make it the
default. `doorman --unregister` takes that back.

## Before a pull request

CI runs these, among others, on macOS, Linux and Windows:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
scripts/coverage.sh                        # the tests; fails on untested lines
cargo test --release --test latency
```

What each kind of test checks, and what to do when one fails, is in
[TESTING.md](TESTING.md).

Add a line under Unreleased in [CHANGELOG.md](CHANGELOG.md) for anything a
user would notice.

## Dependencies

`cargo deny check` holds the crates in `Cargo.lock` to `deny.toml`: no
known advisory or yanked release, only the licenses listed, nothing from a
git repository or another registry. A crate kept at a local path is not
looked at. CI runs it when a manifest, the lock file or the policy
changes, and every Monday, since advisories come out with nothing changing
here. When one fails it, `cargo update -p <crate>` to a fixed release
usually clears it; if there is none, or the advisory does not reach
Doorman, add it to `ignore` in `deny.toml` with the reason. CI also stops
when `Cargo.toml` has moved on without `Cargo.lock`: build once and commit
the lock file.

## Releasing

Rename Unreleased in [CHANGELOG.md](CHANGELOG.md) to the new version and
date, and set that version in `Cargo.toml` and `macos/Info.plist`.
`Cargo.lock` records the version too: run `cargo update --workspace`,
which changes that line alone, and commit it with the rest, or the release
stops at its lock file check. Then push a `v` tag such as `v0.2.0`. The
release takes its notes from that section, and carries the macOS app and a
Linux build, as a `.deb` and as a tarball.
