# Roadmap

What Doorman could do next, and the open questions behind it. Nothing
here is promised or scheduled.

## Windows

Discovery of browsers and profiles is plain Rust; the panel, launching and
the default-browser setup are per platform, under `src/macos/` and
`src/linux/` so far. Windows needs its own.

## Linux

- Try GNOME, KDE, Sway and Hyprland: where the picker appears, whether it
  floats, and whether it gets the keyboard when another app opens a link.
- Browsers installed as Snap or Flatpak.
- An icon of its own, and release builds.

## Stale Safari profiles

Doorman remembers Safari's profile menu to list profiles while Safari is
closed, so a profile renamed or removed since it was last read stays
listed, and its row opens nothing. When Doorman opens, check in the
background that the remembered profiles are still current.

Open question: Safari's menu can only be read while Safari runs. With it
closed, the tabs database lists the profiles, but needs Full Disk Access.

## Order of browsers and profiles

Let people rearrange the rows: which browser comes first, and which
profile inside it. ⌘1 to ⌘9 open rows by position, so the order picked
there is also what the shortcuts open, and has to stay put between links.

## Rules that skip the panel

On macOS, rules by time and source app are in (see the README). Still to do:

- **Place:** at the office, open in the work profile. Needs Location
  Services, one more permission to ask for.
- **Linux:** the rule logic builds and is tested there, but is not wired in:
  nothing tells Doorman which app sent a link, and time rules alone are
  still to be hooked up.
- Waiting for each rule's launch: one that starts and then fails, such as
  Safari's script, loses the link instead of showing the panel.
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

## Speed

Click to panel takes about 290 ms on a quiet machine. About 180 ms of it
is macOS starting the process and AppKit, before any of Doorman's
code runs, so no cache helps there. Building and showing the panel takes
about 60 ms; the measured parts are window creation (~12 ms), building the
rows (~13 ms), fitting the panel's size (~13 ms) and putting it on screen
(~24 ms).

Staying resident, hidden between links, would drop it to roughly 20-40
ms, at the cost of a process always running. Measuring that is pending.
