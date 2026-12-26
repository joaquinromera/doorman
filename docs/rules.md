# Rules

A rule opens matching links without showing the panel. Write them in
`rules.json`, in `~/Library/Application Support/Doorman/` on macOS and in
`$XDG_CONFIG_HOME/doorman/` on Linux, which is `~/.config/doorman/` unless
set. On Windows, which has no installer yet, it is `%APPDATA%\Doorman\`:

```json
[
  { "url": "github.com", "browser": "Chrome", "profile": "Work" },
  { "app": "Slack", "browser": "Brave", "profile": "Work" },
  { "days": ["Mon", "Tue", "Wed", "Thu", "Fri"], "hours": "09:00-18:00",
    "browser": "Chrome", "profile": "Work" }
]
```

| Key | Meaning |
|---|---|
| `browser` | Required. The browser as the panel names it, such as `Chrome`. |
| `profile` | The profile as the panel names it. Leave it out for a row without one, such as plain `Safari`; Chrome-family rows always have one. |
| `url` | Text found anywhere in the link, in any case. `github` also matches a search for it; `github.com` is narrower. |
| `app` | macOS only. The app the link came from, in any case: its bundle id, the name it shows or the name of its file, such as `WhatsApp`. |
| `days` | Any of `Mon`, `Tue`, `Wed`, `Thu`, `Fri`, `Sat`, `Sun`. |
| `hours` | `HH:MM-HH:MM` in local time, the start included and the end not. A later start, as in `22:00-06:00`, runs past midnight; `days` still means the day it is at the click. |

The first rule whose conditions all hold wins; a rule without conditions
always matches. `browser` and `profile` are the names the panel shows, in
any case. An app's bundle id is the surest of its names and comes from
`osascript -e 'id of app "Slack"'`. A rule with `app` never matches when
macOS does not say who sent the link, and never on Linux or Windows, where
nothing says it.

The panel shows as usual when no rule matches, or when the matching rule
names no row or a name that two rows share (later rules are not tried). It
also shows, a moment after the click, when the rule's browser cannot be
opened, as with one that is damaged or being replaced by an update: macOS
refuses to open its app, or on Linux and Windows its program ends with an
error within three seconds. A link that Safari cannot open in its profile opens outside
it, and says so; only one that Safari cannot open at all, or not in a
private window, asks again.

To get the panel although a rule matches, hold Option on macOS until it
appears, then let go: while Option is down the panel only takes clicks. On
Linux and Windows hold Alt as you click. On Linux only X11 reports it; on
Wayland the rules always apply.

Anything wrong in the file, such as an unknown key, turns every rule off.
To see why, why a rule found no row and which rows there are to name, or
how its browser failed, run the app from a terminal. A matching rule opens
the link, and no app sent it, so rules with `app` stay out:

```sh
/Applications/Doorman.app/Contents/MacOS/doorman https://example.com  # macOS
doorman https://example.com                                            # Linux
```
