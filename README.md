# Doorman

Set it as your default browser and every link you click asks where to open:
which browser, and which profile, Safari profiles included.

A Spotlight-like panel pops up. Type to filter, move with the arrow keys,
open with Return or a click. ⌘1 to ⌘9 (Ctrl on Linux) open a row by its
position. Escape opens nothing, and so does a click elsewhere on macOS.
Drag a row by its handle to reorder; the order is remembered.

macOS 26 or later, or Linux with GTK 4.12 or later; Windows and more are
in [ROADMAP.md](ROADMAP.md).

## What it finds

- Chrome, Brave, Edge, Vivaldi and Chromium, one row per profile, with the
  picture Chrome shows for it: the account photo, the built-in avatar
  picked, or the initial on the profile's color. Each also gets a Private
  row, for a window that keeps no history, and a Guest row, which also
  leaves out your bookmarks, extensions and settings.
- On macOS, Safari: one row per profile, or plain Safari without profiles,
  then a Private row. A profile link opens as a tab in that profile's window
  in front, if one is open and Safari is in English. Otherwise, since Safari
  has no way to launch a profile or a private window, Doorman clicks its File
  menu for you. Doorman reads that menu while Safari is open and remembers it
  for when Safari is closed; until then there is only a plain Safari row. A
  private window is recognised by its English title, so with Safari in
  another language it opens without the link. With Full Disk Access each
  profile row shows the profile's symbol, and profiles removed while Safari
  was closed drop out of the list.

The browser's own icon sits smaller on the corner of a profile's picture.

On Linux, browsers installed as distro packages in `/usr/bin`; Snap and
Flatpak ones are not found.

## Install on macOS

Each step below is one we hit setting it up; skipping one fails silently,
so the symptom of each is listed.

1. **Signing certificate**, once per Mac. Asks for your password.

   ```sh
   scripts/create-signing-cert.sh
   ```

   macOS ties permissions to the app's signature. Without this certificate
   the build is signed ad hoc, the signature changes on every rebuild, and
   every permission below has to be granted again.

2. **Build and install.**

   ```sh
   scripts/bundle-macos.sh
   cp -R target/Doorman.app ~/Applications/
   open ~/Applications/Doorman.app
   ```

   It has no window or Dock icon, so nothing seems to happen.

3. **Default browser.** Pick Doorman in System Settings > Desktop &
   Dock > Default web browser. That list may leave it out, since it is not
   signed by a registered developer; then set it from a terminal and accept
   the dialog:

   ```sh
   osascript -l JavaScript -e 'ObjC.import("CoreServices");
     const id = $("io.github.joaquinromera.Doorman");
     $.LSSetDefaultHandlerForURLScheme($("http"), id);
     $.LSSetDefaultHandlerForURLScheme($("https"), id);
     $.LSSetDefaultRoleHandlerForContentType($("public.html"), 0xFFFFFFFF, id)'
   ```

   Symptom if skipped: links open straight in Safari. To go back, pick
   another browser in that System Settings list.

4. **Accessibility**, for Safari profiles: System Settings > Privacy &
   Security > Accessibility, turn on Doorman, or add it with +. It
   reads Safari's File > New Window menu and clicks it. Symptom if skipped:
   only a plain Safari row, and the panel takes seconds while macOS asks.

5. **Automation**, for Safari profiles: allow Doorman to control
   System Events and Safari when asked, the first time you open a link in
   a Safari profile. System Events clicks the profile's menu item; Safari
   gets the link put into the new window, or a new tab of the profile's
   open window.

6. **Files & Folders**, for Chrome profiles: System Settings > Privacy &
   Security > Files & Folders, turn on Doorman's access to other
   apps' data. macOS 27 refuses it without asking. Symptom if skipped: each
   Chrome-family browser shows only "Default".

7. **Full Disk Access**, optional, for Safari profile symbols: System
   Settings > Privacy & Security > Full Disk Access, add Doorman with
   +. The + dialog opens /Applications; press ⌘⇧G and type ~/Applications.
   Safari keeps the symbols in its tabs database, which macOS shields even
   from the other-apps'-data permission and from sudo. Symptom if skipped:
   Safari rows show Safari's icon, nothing else changes.

If a permission seems on but does nothing, the entry belongs to an older
signature: remove Doorman from that list with -, and add it again.

## Install on Linux

Tried on Ubuntu 26.04 with i3 on X11. Other desktops and Wayland should
work but are untested.

1. **Build dependencies**: Rust 1.92 or later and GTK's headers. On Ubuntu
   or Debian, `sudo apt install cargo libgtk-4-dev`.

2. **Build and install** into `~/.local/bin`, registered as a browser:

   ```sh
   scripts/install-linux.sh
   ```

3. **Default browser.**

   ```sh
   xdg-settings set default-web-browser io.github.joaquinromera.Doorman.desktop
   ```

   To go back, run the same with your browser's entry, such as
   `google-chrome.desktop`.

## Development

```sh
cargo test                       # unit, integration and latency tests
scripts/coverage.sh              # fails on untested lines; cargo-llvm-cov
# the rest is macOS only
scripts/bundle-macos.sh && scripts/bench-launch.py
```

`tests/latency.rs` fails when a step on the click-to-panel path passes its
budget. `scripts/bench-launch.py` opens links the way a click does and
prints each startup step, then median, p90 and worst click to panel; it
fails when the median passes `--budget-ms`, 300 by default. Each run pops
the panel up and takes keyboard focus for a moment.

CI runs `tests/latency.rs` in release, apart from coverage, which would slow
it down. It also times picking Chrome until it asks for the page, headless,
and fails past 3 s: `cargo test --release --test open_latency -- --ignored`.
Safari, and whether a window comes forward, have to be checked by hand, with
your terminal's secure keyboard entry on.

To release, rename Unreleased in [CHANGELOG.md](CHANGELOG.md) to the new
version and date, set that version in `Cargo.toml` and
`macos/Info.plist`, and push a `v` tag such
as `v0.2.0`. The release takes its notes from that section.

On Linux the window tests need a display: `scripts/headless.sh cargo test`
gives them a hidden one, using weston. CI requires every measured line to
be tested; the macOS panel and Safari's menu are not measured.

## Privacy

Links never leave your computer. Doorman keeps the order you drag the rows
into and, on macOS, the names in Safari's profile menu, in
`~/Library/Application Support/Doorman/` on macOS, and on Linux in
`$XDG_CONFIG_HOME/doorman/`, which is `~/.config/doorman/` unless set.
Doorman reads each browser's profile list and pictures, and from Safari's
tabs database only the profile rows, then hands the link to the browser you
pick, nothing else.

On macOS the panel asks the system to keep it out of screen capture.
Sharing the whole screen in Google Meet on Safari leaves it out. Developers report that apps
calling ScreenCaptureKit themselves can still capture such windows since
macOS 15, so check before relying on it in Zoom, Teams, Slack, Chrome or a
screen recorder. Sharing a single window or app never shows it, since the
panel is another app's window. On Linux nothing hides it from capture.

## License

0BSD: do what you want with it.
