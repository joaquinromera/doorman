; The installer for Windows, built by scripts/bundle-setup.sh, which gives
; the version. For the current user, so it asks for no administrator.

[Setup]
; Never to change: an update finds what it replaces by it.
AppId={{8C5B1E0F-6D0A-4B0E-9E57-3F2A1D7C64B9}
AppName=Doorman
AppVersion={#Version}
AppPublisher=Joaquin Romera
AppPublisherURL=https://github.com/joaquinromera/doorman
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
DefaultDirName={autopf}\Doorman
DisableDirPage=yes
DisableProgramGroupPage=yes
; What Doorman holds while it has a link: its file cannot be replaced then.
AppMutex=Local\Doorman
SetupIconFile=doorman.ico
UninstallDisplayName=Doorman
UninstallDisplayIcon={app}\Doorman.exe
WizardStyle=modern
OutputDir=..\target
OutputBaseFilename=doorman-windows-x86_64-setup

[Files]
Source: "..\target\release\doorman.exe"; DestDir: "{app}"; DestName: "Doorman.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Doorman"; Filename: "{app}\Doorman.exe"

[Run]
Filename: "{app}\Doorman.exe"; Parameters: "--register"
; Opened by itself it shows its page in Settings, unless it is the default.
Filename: "{app}\Doorman.exe"; Description: "Make Doorman the default browser, in Settings"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\Doorman.exe"; Parameters: "--unregister"; RunOnceId: "Unregister"
