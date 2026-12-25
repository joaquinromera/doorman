# Install on macOS

Each step below is one we hit setting it up; skipping one fails silently,
so the symptom of each is listed.

1. **Install.** Download `Doorman.dmg` from the latest release that has it,
   open it, and drag Doorman to Applications. If you have an older one in
   ~/Applications, move it to the Trash first: with two, macOS may start
   either. Or build it [from source](#from-source).

2. **Open it once.** macOS blocks it, since it is not signed by a registered
   developer. Close the warning without moving Doorman to the Trash. Then,
   within the hour, go to System Settings > Privacy & Security, click Open
   Anyway next to Doorman, and enter your password. It has no window or Dock
   icon. Opened by itself like this, it only sees to the next step, and
   quits.

3. **Default browser.** Accept when macOS asks whether Doorman should be the
   default browser. It asks each time you open Doorman by itself, until it
   is.

   If no question appears, or accepting changes nothing, pick Doorman in
   System Settings > Desktop & Dock > Default web browser. That list may
   leave it out, since it is not signed by a registered developer; then set
   it from a terminal and accept the dialog:

   ```sh
   osascript -l JavaScript -e 'ObjC.import("CoreServices");
     const id = $("io.github.joaquinromera.Doorman");
     $.LSSetDefaultHandlerForURLScheme($("http"), id);
     $.LSSetDefaultHandlerForURLScheme($("https"), id);
     $.LSSetDefaultRoleHandlerForContentType($("public.html"), 0xFFFFFFFF, id)'
   ```

   Local HTML files may keep opening in the browser you had before. To
   change that, select an .html file in Finder, choose File > Get Info, pick
   Doorman under Open with, and click Change All.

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
   +. Safari keeps the symbols in its tabs database, which macOS shields
   even from the other-apps'-data permission and from sudo. Symptom if
   skipped: Safari rows show Safari's icon, nothing else changes.

If a permission seems on but does nothing, the entry belongs to an older
signature: remove Doorman from that list with -, and add it again. Each
release has a signature of its own, so expect this after an update.

## From source

1. **Signing certificate**, once per Mac. Asks for your password.

   ```sh
   scripts/create-signing-cert.sh
   ```

   macOS ties permissions to the app's signature. Without this certificate
   the build is signed ad hoc, the signature changes on every rebuild, and
   every permission above has to be granted again.

2. **Build and install.** Here too, move an older one in ~/Applications to
   the Trash first.

   ```sh
   scripts/bundle-macos.sh
   cp -R target/Doorman.app /Applications/
   open /Applications/Doorman.app
   ```

3. Go on from step 3 above, the default browser.
