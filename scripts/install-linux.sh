#!/bin/sh
# Build Doorman, unless unpacked from a release, and register it as a browser
# for this user. Choosing it as the default stays a separate step.
set -eu
cd "$(dirname "$0")/.."
# A release brings the binary and no sources.
if [ -f Cargo.toml ]; then cargo build --release; fi
bin="$HOME/.local/bin/doorman"
# xdg-open skips a desktop entry whose Exec is quoted, as spaces would need.
case $bin in *" "*) echo "cannot install under a path with spaces: $bin" >&2; exit 1 ;; esac
data="${XDG_DATA_HOME:-$HOME/.local/share}"
apps="$data/applications"
entry=io.github.joaquinromera.Doorman.desktop
icon=io.github.joaquinromera.Doorman.svg
install -D -m 755 target/release/doorman "$bin"
install -D -m 644 "linux/$icon" "$data/icons/hicolor/scalable/apps/$icon"
mkdir -p "$apps"
sed "s|@BIN@|$bin|" "linux/$entry" >"$apps/$entry"
# Only speeds up lookups, and not every desktop ships it.
update-desktop-database "$apps" 2>/dev/null || true
echo "Installed $bin. To make it your default browser:"
echo "  xdg-settings set default-web-browser $entry"
