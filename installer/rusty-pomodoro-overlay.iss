; Windows-Installer (SPEC 14.4): Inno Setup 6, pro Benutzer ohne Adminrechte.
; Bauen nach `cargo build --release`:
;   iscc /DAppVersion=1.4.0 installer\rusty-pomodoro-overlay.iss
; Ergebnis: target\release\rusty-pomodoro-overlay-setup.exe

#ifndef AppVersion
  #define AppVersion "0.0.0-dev"
#endif
; Windows-Versionsinfo braucht Zahlen: "1.4.0-rc.1" ergibt "1.4.0"
#define Bindestrich Pos("-", AppVersion)
#if Bindestrich > 0
  #define ZahlVersion Copy(AppVersion, 1, Bindestrich - 1)
#else
  #define ZahlVersion AppVersion
#endif

#define AppName "Rusty Pomodoro Overlay"
#define AppExe "rusty-pomodoro-overlay.exe"
#define AppUrl "https://github.com/ckroeger/rusty-pomodoro-overlay"

[Setup]
; Fest, nie ändern: daran erkennt Inno ein Update (gleicher Ordner, ein Eintrag)
AppId={{8AFF4933-B4D0-4C19-8DF8-837675A2C545}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=ckroeger
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}
AppUpdatesURL={#AppUrl}/releases
VersionInfoVersion={#ZahlVersion}
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DefaultDirName={autopf}\{#AppName}
DisableDirPage=auto
DisableProgramGroupPage=yes
SetupIconFile=..\assets\app-icon.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
AppMutex=Local\rusty_pomodoro_overlay
CloseApplications=no
LanguageDetectionMethod=uilanguage
ShowLanguageDialog=no
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
OutputDir=..\target\release
OutputBaseFilename=rusty-pomodoro-overlay-setup

[Languages]
; Erste Sprache ist der Rückfall
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[Messages]
de.SetupAppRunningError=Rusty Pomodoro Overlay läuft noch. Bitte im Menü des Tray-Icons auf Beenden klicken und dann OK wählen.
en.SetupAppRunningError=Rusty Pomodoro Overlay is still running. Please click Beenden (Quit) in the tray icon menu, then choose OK.
de.UninstallAppRunningError=Rusty Pomodoro Overlay läuft noch. Bitte im Menü des Tray-Icons auf Beenden klicken und dann OK wählen.
en.UninstallAppRunningError=Rusty Pomodoro Overlay is still running. Please click Beenden (Quit) in the tray icon menu, then choose OK.

[CustomMessages]
de.Autostart=Mit Windows starten
en.Autostart=Start with Windows
de.Starten=Rusty Pomodoro Overlay starten
en.Starten=Launch Rusty Pomodoro Overlay

[Tasks]
Name: "autostart"; Description: "{cm:Autostart}"; Flags: unchecked

[Files]
Source: "..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"

[Registry]
; Derselbe Wert wie aus der App (SPEC 10.3); nur bei gewählter Aufgabe geschrieben
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "RustyPomodoroOverlay"; ValueData: """{app}\{#AppExe}"""; Tasks: autostart

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:Starten}"; Flags: postinstall nowait skipifsilent

[Code]
// Den Autostart-Wert immer entfernen, auch wenn ihn die App statt des Setups gesetzt hat,
// dazu die GPU-Wahl, die die App für die installierte Exe einträgt (SPEC 2.1)
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'RustyPomodoroOverlay');
    RegDeleteValue(HKCU, 'Software\Microsoft\DirectX\UserGpuPreferences', ExpandConstant('{app}\{#AppExe}'));
  end;
end;
