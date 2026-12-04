#!/bin/sh
# Build Doorman and register it as a browser for this user. Choosing it as
# the default stays a separate step.
set -eu
cd "$(dirname "$0")/.."
cargo build --release
bin="$HOME/.local/bin/doorman"
# xdg-open skips a desktop entry whose Exec is quoted, as spaces would need.
case $bin in *" "*) echo "cannot install under a path with spaces: $bin" >&2; exit 1 ;; esac
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
entry=io.github.joaquinromera.Doorman.desktop
install -D -m 755 target/release/doorman "$bin"
mkdir -p "$apps"
sed "s|@BIN@|$bin|" "linux/$entry" >"$apps/$entry"
# Only speeds up lookups, and not every desktop ships it.
update-desktop-database "$apps" 2>/dev/null || true
echo "Installed $bin. To make it your default browser:"
echo "  xdg-settings set default-web-browser $entry"
