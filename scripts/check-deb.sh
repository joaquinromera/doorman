#!/bin/sh
# Install the package bundle-deb.sh built, check that the desktop would offer
# Doorman for links and can start it, and remove it again. Uses sudo, unless
# run as root.
set -eu
cd "$(dirname "$0")/.."
entry=io.github.joaquinromera.Doorman.desktop
as_root() { if [ "$(id -u)" = 0 ]; then "$@"; else sudo "$@"; fi; }
fail() { echo "$1" >&2; exit 1; }
# Looks past the user's own entries, which could stand in for the package's.
offered_for() { XDG_DATA_HOME=/nonexistent gio mime "x-scheme-handler/$1" | grep -q "$entry"; }
if dpkg -s doorman >/dev/null 2>&1; then fail "a doorman package is installed already"; fi

# A check that fails leaves nothing installed either.
clean_up() {
    ! dpkg -s doorman >/dev/null 2>&1 || as_root apt-get remove -y doorman || true
}
trap clean_up EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

as_root apt-get install -y "./target/doorman-linux-$(uname -m).deb"
for scheme in http https; do
    offered_for "$scheme" || fail "not offered for $scheme links"
done
# Without %U it would start, but never be given the link.
grep -qx 'Exec=/usr/bin/doorman %U' "/usr/share/applications/$entry" || fail "would not be given the link"
# It quits at once when given nothing it can open.
timeout 30 dbus-run-session -- /usr/bin/doorman "javascript://alert(1)" || fail "does not start"

as_root apt-get remove -y doorman
if [ -e /usr/bin/doorman ]; then fail "the program is left after removal"; fi
for scheme in http https; do
    if offered_for "$scheme"; then fail "still offered for $scheme links after removal"; fi
done
echo "The package installs, starts and is removed"
