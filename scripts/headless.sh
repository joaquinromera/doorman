#!/bin/sh
# Run a command against a display and a D-Bus session of its own, so GTK
# tests open windows nobody sees. Needs weston.
set -eu
runtime=$(mktemp -d)
export XDG_RUNTIME_DIR="$runtime"
# Without --idle-time=0 it blanks the screen after five minutes with no input,
# as long mutant runs take, and then lays no window out.
weston --backend=headless --idle-time=0 --socket=doorman-test >"$runtime/weston.log" 2>&1 &
weston=$!
# End weston and remove its folder. GVfs and the document portal mount real
# files in there: what cannot be unmounted is left alone, never emptied.
clean_up() {
    kill "$weston" 2>/dev/null || true
    wait "$weston" 2>/dev/null || true
    for mount in "$runtime/gvfs" "$runtime/doc"; do
        ! mountpoint -q "$mount" || fusermount3 -u "$mount" || true
    done
    rm -rf --one-file-system -- "$runtime" || true
}
trap clean_up EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
for _ in $(seq 50); do
    [ -S "$runtime/doorman-test" ] && break
    sleep 0.1
done
# Its log goes with the folder, so say now why there is no display.
[ -S "$runtime/doorman-test" ] || cat "$runtime/weston.log" >&2
unset DISPLAY
export WAYLAND_DISPLAY=doorman-test GDK_BACKEND=wayland GSK_RENDERER=cairo
# No screen reader to talk to, and looking for one logs errors.
export GTK_A11Y=none
dbus-run-session -- "$@"
