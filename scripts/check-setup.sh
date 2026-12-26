#!/bin/sh
# Run the installer bundle-setup.sh built, check that Windows would offer
# Doorman for links and can start it, and uninstall it again. Runs on
# Windows, under Git Bash, for the current user.
set -eu
cd "$(dirname "$0")/.."
# Git Bash would take what starts with a slash for a path.
export MSYS2_ARG_CONV_EXCL='*'
folder="$(cygpath "$LOCALAPPDATA")/Programs/Doorman"
shortcut="$(cygpath "$APPDATA")/Microsoft/Windows/Start Menu/Programs/Doorman.lnk"
fail() { echo "$1" >&2; exit 1; }
registered() { reg query 'HKCU\Software\RegisteredApplications' /v Doorman >/dev/null 2>&1; }
# What Windows runs for a link.
command_for_links() { reg query 'HKCU\Software\Classes\Doorman.Link\shell\open\command' /ve 2>/dev/null; }
silently() { "$@" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART; }
if [ -e "$folder" ] || registered; then fail "Doorman is installed or registered already"; fi

# It goes on in a copy of itself after this ends.
uninstall() {
    silently "$folder/unins000.exe"
    for _ in $(seq 60); do
        [ -e "$folder" ] || return 0
        sleep 0.5
    done
    fail "the program is left after uninstalling"
}
# A check that fails leaves nothing installed either.
clean_up() { [ ! -e "$folder/unins000.exe" ] || silently "$folder/unins000.exe" || true; }
trap clean_up EXIT

# Twice, as an update installs over what is there.
for _ in 1 2; do
    silently target/doorman-windows-x86_64-setup.exe || fail "does not install"
done
registered || fail "not registered as a browser"
command_for_links | grep -qF '\Programs\Doorman\Doorman.exe" "%1"' || fail "would not be given the link"
[ -e "$shortcut" ] || fail "not in the Start menu"
# Not every Windows has this library.
if grep -qi vcruntime "$folder/Doorman.exe"; then fail "needs Microsoft's C runtime"; fi
# It quits at once when given nothing it can open.
timeout 30 "$folder/Doorman.exe" "javascript://alert(1)" || fail "does not start"

uninstall
if registered || command_for_links; then fail "still registered after uninstalling"; fi
if [ -e "$shortcut" ]; then fail "still in the Start menu after uninstalling"; fi
echo "The installer installs, updates, registers and uninstalls Doorman"
