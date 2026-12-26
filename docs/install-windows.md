# Install on Windows

Tried on Windows 11. Windows 10 should work but is untested. Doorman is new
here: the picker has no search, shortcuts, scrolling, pictures or dark mode
[yet](https://github.com/joaquinromera/doorman/issues/114).

1. **Install.** Download `doorman-windows-x86_64-setup.exe` from the latest
   release that has it, and open it. Windows may say it protected your PC,
   since the installer is not signed: click More info, then Run anyway. It
   installs for you alone and asks for no administrator.

2. **Default browser.** Leave the box on the last page ticked. Settings opens
   at Doorman's page: click Set default next to "Make Doorman your default
   browser". Opening Doorman from the Start menu brings that page back, until
   it is the default. On Windows 10, or a Windows 11 without the updates of
   April 2023, look for Doorman in Settings > Apps > Default apps.

   Windows may ask once more which app opens links: pick Doorman, and Always.

Doorman opens links in Chrome, Brave, Edge, Vivaldi and Chromium. Your
[rules](rules.md) are in `%APPDATA%\Doorman\`.

To update, run the newer installer.

## Remove it

Uninstall Doorman in Settings > Apps > Installed apps. Windows then asks what
opens the next link. Your rules stay in `%APPDATA%\Doorman\`.

## From source

With Rust 1.92 or later, Microsoft's C++ build tools, Git and
[Inno Setup](https://jrsoftware.org/isinfo.php) 6.3 or a later 6, in Git Bash:

```sh
scripts/bundle-setup.sh
```

That makes `target/doorman-windows-x86_64-setup.exe`. Or do without the
installer: put `target\release\doorman.exe` where it can stay and open it,
which registers it as a browser and opens Settings. `doorman --unregister`
takes that back.
