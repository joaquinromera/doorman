# Doorman

Set it as your default browser and every link you click asks where to open:
which browser, and which profile, Safari profiles included.

A Spotlight-like panel pops up. Type to filter, move with the arrow keys,
open with Return or a click. Escape or a click elsewhere opens nothing.

macOS 26 or later for now; Windows and Linux are planned.

## What it finds

- Chrome, Brave, Edge, Vivaldi and Chromium, one row per profile, with the
  picture Chrome shows for it: the account photo, the built-in avatar
  picked, or the initial on the profile's color.
- Safari, one row per profile while Safari is running, plain Safari
  otherwise. Safari has no way to launch a profile, so Doorman clicks
  File > New Window > New *Profile* Window for you. With Full Disk Access
  each row shows the profile's symbol.

The browser's own icon sits smaller on the corner of a profile's picture.

## Install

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
   gets the link put into the new window.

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

## Undecided: fewer permissions

Seven steps, five of them in Privacy & Security, is too much to ask of most
people. What each permission buys and whether it can go:

| Permission | Buys | Can it go? |
|---|---|---|
| Default browser | the whole point | no |
| Other apps' data | Chrome profile names and pictures | hard: macOS 27 guards Chrome's folder |
| Accessibility | listing Safari profiles, clicking the menu | hard: Safari offers no other way to list them |
| Automation of System Events | clicking Safari's menu | yes: Accessibility can click the menu item itself, faster too |
| Automation of Safari | putting the link in the new window | maybe: hand Safari the link once the new profile window is in front, if Safari then opens it in that profile; needs a test |
| Full Disk Access | Safari profile symbols | already optional, so the docs could say so up front |

Also planned:

- Every permission tied to the feature it enables. With none granted,
  Doorman still offers each browser, without profiles. A row in the
  panel should say what is missing and open the right Settings page,
  instead of profiles silently missing.
- A Developer ID signature and notarization, which needs a paid Apple
  Developer account (99 USD a year). Then System Settings lists the app as
  a default browser, and permission prompts name a known developer.

## Undecided: speed

Click to panel takes about 290 ms on a quiet machine. About 180 ms of it
is macOS starting the process and AppKit, before any of Doorman's
code runs, so no cache helps there. Building and showing the panel takes
about 60 ms; the measured parts are window creation (~12 ms), building the
rows (~13 ms), fitting the panel's size (~13 ms) and putting it on screen
(~24 ms).

Staying resident, hidden between links, would drop it to roughly 20-40
ms, at the cost of a process always running. Measuring that is pending.

## Development

```sh
cargo test                       # unit, integration and latency tests
scripts/bundle-macos.sh && scripts/bench-launch.py
```

`tests/latency.rs` fails when a step on the click-to-panel path passes its
budget. `scripts/bench-launch.py` opens links the way a click does and
prints each startup step, then median, p90 and worst click to panel; it
fails when the median passes `--budget-ms`, 300 by default. Each run pops
the panel up and takes keyboard focus for a moment.

## Privacy

Links never leave your Mac. Doorman reads each browser's profile list
and pictures, and from Safari's tabs database only the profile rows, then
hands the link to the browser you pick, nothing else.

The panel asks macOS to keep it out of screen capture. Sharing the whole
screen in Google Meet on Safari leaves it out. Developers report that apps
calling ScreenCaptureKit themselves can still capture such windows since
macOS 15, so check before relying on it in Zoom, Teams, Slack, Chrome or a
screen recorder. Sharing a single window or app never shows it, since the
panel is another app's window.

## License

0BSD: do what you want with it.
