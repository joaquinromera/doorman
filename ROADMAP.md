# Roadmap

What Doorman could do next, and the open questions behind it. Nothing
here is promised or scheduled. Known bugs are in the
[issues](https://github.com/joaquinromera/doorman/issues).

## Windows

Done: finding Chrome, Brave, Edge, Vivaldi and Chromium with their
profiles, and the command that opens a link in each, tested in CI and
tried on Windows 11 with all five installed.
Running `doorman <link>` on Windows shows a picker with the rows, to move
through with the arrows and open with Return or a click.

Left to do:

- [One Doorman](https://github.com/joaquinromera/doorman/issues/113) for all
  links, and rules, which need the picker to fall back on.
- [The rest of the picker](https://github.com/joaquinromera/doorman/issues/114):
  search, shortcuts, scrolling, pictures and reordering.
- [Registering as a browser](https://github.com/joaquinromera/doorman/issues/115),
  so Doorman can be the default one, and then
  [an installer](https://github.com/joaquinromera/doorman/issues/108).
- Browsers installed from the Microsoft Store.

## Linux

- Try GNOME, KDE, Sway and Hyprland: where the picker appears, whether it
  floats, and whether it gets the keyboard when another app opens a link.
- When several links wait, let the next picker have the keyboard on Wayland
  too. An app can only ask for it there, and Sway refuses: a browser that
  was closed and is started for one link takes it from the next picker.
- Try the Snap and Flatpak browsers on other distributions than Ubuntu, and
  find Snaps where they are mounted elsewhere than `/snap/bin`.

## Reordering many rows

- macOS: scroll the rows while one is dragged to their edge. With more than
  ten rows, or than fit the screen, a row can only be dropped on one that
  shows.

## Stale Safari profiles

While Safari is closed, Doorman lists the profiles it remembers from its
menu, less those the tabs database no longer has. Still missing:

- A profile renamed while Safari is closed drops out under its old name
  and is not listed under the new one; a new profile is not listed either.
  Opening Safari fixes both at the next link.
- Without Full Disk Access nothing can be checked, and a removed or renamed
  profile stays listed, with a row that opens Safari outside the profile.

## Rules that skip the panel

Rules by link text and time are in, and by source app on macOS (see
[docs/rules.md](docs/rules.md)). Still to do:

- **Place:** at the office, open in the work profile. Needs Location
  Services, one more permission to ask for.
- **Source app on Linux:** nothing there tells Doorman which app sent a
  link. On Wayland nothing tells it that Alt is held either, so a rule
  cannot be overridden from the keyboard.
- **Windows:** rules are not looked at yet; see above.
- A way to write rules without editing JSON.

## Fewer permissions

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

[Pull request 8](https://github.com/joaquinromera/doorman/pull/8) drops
Automation of System Events, and adds a row that asks for Accessibility
when it is missing. It has not driven a real Safari yet.

## Speed

Click to panel took about 290 ms on a quiet machine, measured on
2026-12-03; run `scripts/bench-launch.py` again before relying on it.
About 180 ms of it is macOS starting the process and AppKit, before any of
Doorman's code runs, so no cache helps there. Building and showing the
panel takes about 60 ms; the measured parts are window creation (~12 ms),
building the rows (~13 ms), fitting the panel's size (~13 ms) and putting
it on screen (~24 ms).

Staying resident, hidden between links, would drop it to roughly 20-40
ms, at the cost of a process always running.
[Pull request 4](https://github.com/joaquinromera/doorman/pull/4) adds an
opt-in resident mode to measure that; it has not been run yet.
