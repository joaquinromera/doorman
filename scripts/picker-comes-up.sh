#!/bin/sh
# Start the app with a link, so that it shows its picker, and fail when the
# picker is not up within half a minute. A second start hands its own link
# to the first and leaves, which takes the first having shown its picker
# and listening again. Needs a display, a D-Bus session of its own, as the
# app is one per session, and gdbus.
set -eu
app=target/release/doorman
name=io.github.joaquinromera.Doorman
# A folder with no rules in it, so no link opens a browser.
export XDG_CONFIG_HOME="$XDG_RUNTIME_DIR/no-config"
# Drawn as the app itself chooses, not as headless.sh does.
unset GSK_RENDERER
"$app" https://a.example >/dev/null 2>&1 &
first=$!
trap 'kill $first 2>/dev/null' EXIT
# The second waits for the first to have the name, or it would be the one
# to show a picker.
gdbus wait --session --timeout 30 "$name" &&
    timeout 30 "$app" https://b.example &&
    exit
echo "start ${1:-}: the picker was not up after 30 s" >&2
exit 1
