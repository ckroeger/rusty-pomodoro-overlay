# Techniken für einen Windows-Installer

Recherche zum Ticket [04 – Techniken für einen Windows-Installer](../tickets/04-installer-techniken.md). Stand: 29.11.2026.

Ausgangslage: eine einzelne Exe (~6,5 MB), Daten unter `%USERPROFILE%\.rusty_pomodoro_overlay\`, Autostart als Wert `RustyPomodoroOverlay` unter `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, eine Instanz pro Benutzer über den Mutex `Local\rusty_pomodoro_overlay` (SPEC 10.2, 10.3).

## Kurzfassung

- **Empfehlung: Inno Setup**, Installation pro Benutzer, zunächst unsigniert. Es deckt alle Anforderungen mit Bordmitteln ab und ist auf `windows-latest` vorinstalliert.
- **winget** ist kein eigener Installer, sondern ein Verteilweg. Er setzt später auf den Inno-Installer auf.
- **Signieren** ist für eine Privatperson in Deutschland derzeit teuer oder unmöglich: Artifact Signing gibt es für Einzelpersonen nur in den USA und Kanada. Ohne Signatur warnt SmartScreen bei jedem Release neu.
- **MSIX** passt schlecht: Pflicht zur Signatur, und Schreibzugriffe auf `HKCU` werden virtualisiert. Der Autostart über `Run` würde nicht wirken.

## Vergleich

| Kriterium | Inno Setup | NSIS | MSI (WiX / cargo-wix) | MSIX | winget |
|---|---|---|---|---|---|
| Aktuelle Version | 7.1.1 (28.10.2026), 6.7.4 parallel | 3.13 (27.09.2026) | WiX 7.0.1; cargo-wix kann v3 und v4+ | – | Client mit Manifest 1.12 |
| Pro Benutzer ohne Admin | ja, `PrivilegesRequired=lowest`; Uninstall-Eintrag in HKCU | ja, `RequestExecutionLevel user`, alles selbst schreiben | ja, `Package Scope="perUser"`; installiert nach `%LocalAppData%\Programs` | ja, Pakete sind immer pro Benutzer | ja, `Scope: user` (bei Portable unter `%LOCALAPPDATA%\Microsoft\WinGet\Packages`) |
| Startmenü-Eintrag | ja, `[Icons]` | ja, `CreateShortcut` | ja, Shortcut-Element | ja, automatisch | Portable: nein; sonst über den Installer |
| *Apps & Features* + Deinstallation | ja, automatisch | ja, Registry-Einträge selbst schreiben | ja, automatisch | ja, automatisch | Portable: ja; sonst über den Installer |
| Update über ältere Version | ja, gleiche `AppId` | selbst bauen | ja, `MajorUpgrade` | ja, höhere Version | `winget upgrade`, nutzt den Installer |
| Autostart-Wert beim Deinstallieren entfernen | ja, `[Registry]` mit `dontcreatekey` + `uninsdeletevalue` (deklarativ) | ja, `DeleteRegValue HKCU …` | nur mit Custom Action; MSI kann einen einzelnen Wert beim Deinstallieren nicht entfernen | entfällt: `HKCU`-Schreibzugriffe landen in einer privaten Ablage und verschwinden mit dem Paket; `Run` wirkt dann aber nicht, Autostart bräuchte `windows.startupTask` | Portable: nein |
| Laufende Instanz | `AppMutex` blockiert Setup und Uninstall, bis die App beendet ist; `CloseApplications` schließt über den Restart Manager | selbst bauen (`OpenMutex` per `System`-Plugin) | Restart Manager für Dateien in Benutzung; `util:CloseApplication` | – (nicht geprüft) | Upgrade: Hinweis „Programm schließen“ oder `--force` |
| Datenordner `%USERPROFILE%\.rusty_pomodoro_overlay\` | bleibt; Löschen per `[UninstallDelete]` möglich | bleibt; `RMDir /r` möglich | bleibt; Löschen nur per Custom Action / `util:RemoveFolderEx` | bleibt (liegt außerhalb von AppData) | Portable: bleibt |
| Auf `windows-latest` (Server 2025) | **vorinstalliert: 6.7.1** | nicht gelistet, nachinstallieren | vorinstalliert nur WiX 3.14; v7 per `dotnet tool install` | Windows SDK 10.0.26100 vorinstalliert | Manifest wird per PR an `winget-pkgs` gegeben |
| Signatur nötig | nein (Warnung) | nein (Warnung) | nein (Warnung) | **ja**, sonst keine Installation | nein; Defender- und Virenscan bei Aufnahme |
| Lizenz | frei; seit 6.5 werden kommerzielle Nutzer um eine Lizenz gebeten | zlib, frei | MS-RL; WiX 6/7 verlangen Annahme der OSMF-EULA, Gebühr erst ab 10.000 US$ Jahresumsatz | – | MIT (Repo) |
| Aufwand | niedrig: ein `.iss` mit ~40 Zeilen | mittel: alles von Hand | mittel bis hoch: XML, GUIDs, Custom Action für `Run` | hoch: Manifest, Signatur, Autostart umbauen | niedrig, aber erst wenn ein Installer existiert |

## Je Kandidat

### Inno Setup

- **Pro Benutzer:** Im Modus ohne Admin legt Setup die Startmenü-Gruppe im Profil an, `{auto…}`-Konstanten zeigen auf Benutzerordner, Uninstall-Infos landen unter `HKEY_CURRENT_USER` ([Non Administrative Install Mode](https://jrsoftware.org/ishelp/topic_admininstallmode.htm)).
- **Autostart entfernen:** `[Registry]` mit `Root: HKCU`, `Flags: dontcreatekey uninsdeletevalue`. `dontcreatekey` legt nichts an, wenn der Schlüssel fehlt; `uninsdeletevalue` löscht den Wert beim Deinstallieren ([Registry section](https://jrsoftware.org/ishelp/topic_registrysection.htm)). Der `Run`-Schlüssel existiert auf jedem System. Ob Setup dann trotzdem einen leeren Wert anlegt, ist im Test zu prüfen. Notfalls per `[Code]` in `CurUninstallStepChanged` mit `RegDeleteValue`.
- **Laufende Instanz:** `AppMutex` prüft beim Start von Setup und Uninstall auf benannte Mutexe und hält den Benutzer an, bis die App beendet ist ([AppMutex](https://jrsoftware.org/ishelp/topic_setup_appmutex.htm)). Die Doku zeigt nur `Global\`-Beispiele. Setup läuft in derselben Sitzung, `Local\rusty_pomodoro_overlay` sollte daher passen. Im Test prüfen. `CloseApplications` schließt Apps über den Restart Manager, wenn Dateien ersetzt werden müssen ([CloseApplications](https://jrsoftware.org/ishelp/topic_setup_closeapplications.htm)).
- **Lizenz:** „All commercial users of Inno Setup are requested to purchase a commercial license“ ([isinfo](https://jrsoftware.org/isinfo.php)). Kommerzielle Lizenzen gibt es seit 6.5.0 ([Revision History](https://jrsoftware.org/files/is7-whatsnew.htm)). Für ein privates Projekt ohne Umsatz kein Thema.
- **Inno 7:** 32- und 64-Bit-Ausgabe; 64-Bit-Installer über `SetupArchitecture=x64` ([Revision History](https://jrsoftware.org/files/is7-whatsnew.htm)). Auf dem Runner liegt 6.7.1; das reicht.

### NSIS

- Aktuell 3.13 vom 27.09.2026 ([Download](https://nsis.sourceforge.io/Download)).
- `RequestExecutionLevel user` fordert keine Adminrechte an ([Scripting Reference](https://nsis.sourceforge.io/Docs/Chapter4.html)). Uninstall-Eintrag, Shortcut, Upgrade-Erkennung und Mutex-Prüfung sind Handarbeit.
- Nicht auf dem Runner-Image gelistet ([Windows2025-Readme](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-Readme.md)).
- Kann alles, kostet aber mehr Skript als Inno. Kein Vorteil für eine Ein-Datei-App.

### MSI mit WiX / cargo-wix

- WiX 7.0.0 erschien am 06.04.2026; das .NET-Tool `wix` steht bei 7.0.1 ([FireGiant-Blog](https://www.firegiant.com/blog/2026/4/6/wix-v7-heatwave-and-heatwave-build-tools-are-released/), [NuGet `wix`](https://www.nuget.org/packages/wix)). Die Werkzeuge laufen erst nach `wix eula accept wix7` ([Release notes](https://docs.firegiant.com/wix/whatsnew/releasenotes/)).
- OSMF: Organisationen mit mehr als 10.000 US$ Jahresumsatz müssen das Projekt sponsern ([OSMF](https://docs.firegiant.com/wix/osmf/)).
- `cargo-wix` unterstützt WiX v3 und v4+ ([cargo-wix](https://github.com/volks73/cargo-wix)). Die Standardvorlage ist pro Maschine; pro Benutzer erfordert eine angepasste `.wxs`.
- Pro Benutzer: `Package/@Scope` kennt per-machine, per-user oder beides ([Package](https://docs.firegiant.com/wix/schema/wxs/package/)). Windows Installer legt per-user-Dateien nach `%LocalAppData%\Programs` und fragt nicht nach UAC ([Single Package Authoring](https://learn.microsoft.com/en-us/windows/win32/msi/single-package-authoring)).
- **Schwachpunkt:** Laut WiX-Doku gibt es keinen Standardweg, einen einzelnen Registry-Wert beim Deinstallieren zu entfernen; `RemoveRegistryKey` löscht nur ganze Schlüssel ([RemoveRegistryValue](https://docs.firegiant.com/wix/schema/wxs/removeregistryvalue/), [RemoveRegistryKey](https://docs.firegiant.com/wix/schema/wxs/removeregistrykey/)). Der `Run`-Schlüssel darf nicht weg. Also Custom Action, z. B. die Exe mit einem Schalter zum Abschalten des Autostarts aufrufen.
- Auf dem Runner ist nur WiX 3.14 vorinstalliert ([Windows2025-Readme](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-Readme.md)); v7 kommt per `dotnet tool`.

### MSIX

- Pakete installieren immer pro Benutzer ([Behind the scenes](https://learn.microsoft.com/en-us/windows/msix/desktop/desktop-to-uwp-behind-the-scenes)).
- **Signatur ist Pflicht:** „Windows requires MSIX packages to be signed with a valid code signing certificate“, und das Zertifikat muss dem Gerät vertraut sein ([Sign an MSIX package](https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview)). Selbstsigniert geht nur für Tests.
- **Registry:** „All writes under HKCU are copied on write to a private per-user, per-app location“ (für virtualisierte Apps) ([Behind the scenes](https://learn.microsoft.com/en-us/windows/msix/desktop/desktop-to-uwp-behind-the-scenes)). Der `Run`-Wert der App käme bei Windows nicht an. Autostart müsste über die Erweiterung `windows.startupTask` laufen ([desktop:Extension](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-desktop-extension)). Das wäre ein Umbau von SPEC 10.3.
- Der Datenordner liegt unter `%USERPROFILE%`, nicht unter AppData. Er wird nicht virtualisiert und bleibt nach dem Deinstallieren.
- **Store-Weg:** Konten für Einzelentwickler sind seit dem neuen Ablauf kostenlos, mit Ausweisprüfung ([Developer account](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account)). Der Store signiert MSIX bei der Einreichung kostenlos ([Sign an MSIX package](https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview)), und Store-Apps sehen keine SmartScreen-Warnung ([SmartScreen reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)). Das ist der einzige kostenlose Weg ohne Warnung, kostet aber den Autostart-Umbau und den Store-Prozess.

### winget

- Kein Installer-Format, sondern ein Katalog. Unterstützte `InstallerType`: `exe`, `msi`, `msix`, `inno`, `wix`, `nullsoft`, `appx`, `font`, dazu `portable` und `zip` ([Manifest](https://learn.microsoft.com/en-us/windows/package-manager/package/manifest), [installer.md](https://github.com/microsoft/winget-pkgs/blob/master/doc/manifest/schema/1.12.0/installer.md)). Bei `inno` setzt winget die stillen Schalter selbst.
- **Portable** (nur die Exe): winget legt sie unter `%LOCALAPPDATA%\Microsoft\WinGet\Packages` ab, setzt einen Link in `…\WinGet\Links`, legt einen Eintrag in *Apps & Features* an, aber **keinen Startmenü-Eintrag** ([Spec #182](https://github.com/microsoft/winget-cli/blob/master/doc/specs/%23182%20-%20Support%20for%20installation%20of%20portable%20standalone%20apps.md)). Den `Run`-Wert räumt niemand auf. Für eine Tray-App ungeeignet.
- **Aufnahme:** PR an `microsoft/winget-pkgs`, automatische Prüfung mit Defender und weiteren Virenscannern, dann manuelle Freigabe. Erwartet: stille Installation, saubere Deinstallation für Admins und Nicht-Admins, Installer direkt vom Herausgeber (GitHub-Release passt) ([Repository](https://learn.microsoft.com/en-us/windows/package-manager/package/repository)). Eine Signatur wird nicht verlangt.

## Signieren und SmartScreen

### Was ohne Signatur passiert

- Unsigniert: „Windows protected your PC“; der Benutzer muss „Trotzdem ausführen“ wählen. Firmenrichtlinien können das ganz verhindern ([SmartScreen reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)).
- Unsignierte Dateien bauen Reputation pro Hash auf. Jede neue Version startet bei null.
- Auch signiert warnt SmartScreen zunächst („unrecognized“), zeigt aber den Herausgeber. Reputation entsteht über Wochen und hunderte Installationen. EV-Zertifikate umgehen SmartScreen nicht mehr.
- **Smart App Control** (Windows 11) kann unsignierte Dateien ohne Reputation ganz blockieren, nicht nur warnen ([SmartScreen reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)).
- Die Warnung betrifft den heruntergeladenen Installer. `cargo install` baut lokal und ist davon nicht betroffen.

### Was Signieren kostet

| Weg | Kosten | Für Privatperson in DE? |
|---|---|---|
| Artifact Signing (früher Trusted Signing) | Basic 9,99 US$/Monat für 5.000 Signaturen, Premium 99,99 US$/Monat; Abrechnung ab Kontoanlage, nicht anteilig ([SmartScreen reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation), [Preise](https://azure.microsoft.com/pricing/details/artifact-signing/), [FAQ](https://learn.microsoft.com/en-us/azure/artifact-signing/faq)) | **Nein.** „Individual developers must be located in the United States or Canada.“ Organisationen in der EU ja ([Quickstart](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart)), laut MSIX-Doku mit mindestens drei Jahren Steuerhistorie ([Sign an MSIX package](https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview)). Kein Free/Trial-Abo. |
| OV-Zertifikat einer CA | ca. 300–500 US$/Jahr ([Sign an MSIX package](https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview)); Schlüssel auf Hardware-Token oder Cloud-HSM, im CI umständlich (nicht in dieser Recherche nachgelesen) | ja |
| Microsoft Store (MSIX) | 0 €, Store signiert | ja, aber nur MSIX-Weg mit Umbau des Autostarts |
| Selbstsigniert | 0 € | bringt nichts, gleiches Verhalten wie unsigniert |

## GitHub Actions (`windows-latest`)

`windows-latest` zeigt auf Windows Server 2025 ([runner-images](https://github.com/actions/runner-images)). Vorinstalliert laut [Windows2025-Readme](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-Readme.md) (Image 20261124):

- Inno Setup 6.7.1
- WiX Toolset 3.14.1 (nicht v7)
- Windows SDK 10.0.26100 (SignTool, MakeAppx)
- Rust 1.100.0
- NSIS: nicht gelistet

## Empfehlung

**Inno Setup, pro Benutzer, unsigniert.**

Begründung:

1. Deckt jede Anforderung deklarativ ab: ohne Admin, Startmenü, *Apps & Features*, Update über gleiche `AppId`, `Run`-Wert beim Deinstallieren entfernen, laufende Instanz über `AppMutex` erkennen.
2. Auf `windows-latest` vorinstalliert. Ein Schritt `iscc setup.iss` reicht.
3. Kleinster Aufwand. MSI bräuchte für den `Run`-Wert eine Custom Action, NSIS alles von Hand, MSIX einen Umbau des Autostarts plus Signatur.
4. winget kann später mit `InstallerType: inno` auf denselben Installer zeigen.

Signieren vorerst nicht. Artifact Signing ist für eine Privatperson in Deutschland nicht verfügbar; ein OV-Zertifikat kostet jährlich und verhindert die Warnung anfangs trotzdem nicht. README und Release-Text sollen die SmartScreen-Warnung erklären. Wird sie zum Problem, ist der Microsoft Store mit MSIX der kostenlose Ausweg, dann mit `windows.startupTask` statt `Run`.

## Offene Punkte für Ticket 05

- Im Test prüfen: `AppMutex=Local\rusty_pomodoro_overlay` greift; `dontcreatekey uninsdeletevalue` legt bei bestehendem `Run`-Schlüssel keinen leeren Wert an.
- Datenordner beim Deinstallieren löschen oder behalten (Rückfrage per `[Code]` möglich).
- Autostart zeigt auf die Exe, aus der er eingeschaltet wurde. Nach Wechsel von `cargo install` auf den Installer zeigt ein alter Eintrag auf `%USERPROFILE%\.cargo\bin\…`. Klären, ob der Installer das korrigiert.
- Restart Manager sendet beim Schließen vermutlich `WM_QUERYENDSESSION`/`WM_ENDSESSION`; die App sichert dann ihre Einstellungen (SPEC 10.4). Im Test bestätigen.
