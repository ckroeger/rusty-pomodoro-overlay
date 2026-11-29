---
title: Windows-Installer
labels: [wayfinder:grilling]
status: closed
assignee: ckr
blocked_by: [03, 04]
---

# Windows-Installer

## Question

Wie sieht der Windows-Installer für v1.3.0 aus? Welche Technik (nach dem Vergleich in [Techniken für einen Windows-Installer](04-installer-techniken.md)), Installation pro Benutzer oder für alle, Installationsort, Startmenü-Eintrag, Autostart als Option im Installer oder weiter nur im Einstellungsfenster? Was passiert beim Deinstallieren mit Autostart-Eintrag, Einstellungen und Themes unter `%USERPROFILE%\.rusty_pomodoro_overlay\`, und mit einer laufenden Instanz? Wie verhält sich ein Update über eine ältere Version? Wird er in der [Build-Pipeline](03-build-pipeline.md) gebaut und dem Release beigelegt? Bleibt `cargo install` als zweiter Weg? Ergebnis: Verhalten für die SPEC, inklusive Änderung der bisherigen Aussage „kein Installer“.

## Kontext

- In v1 war die Verteilung ausdrücklich nur `cargo build` / `cargo install` ([SPEC.md](../../../../SPEC.md), Out of scope der [ersten Karte](../../pomodoro-overlay-spec/map.md)).
- Autostart über `HKCU\…\Run`, zeigt auf die Exe, aus der er eingeschaltet wurde.
- Aus [Build-Pipeline](03-build-pipeline.md): Release-Drafts mit Exe, SBOM und `SHA256SUMS.txt` entstehen per Tag auf GitHub Actions (`windows-latest`). `Cargo.toml` auf `main` trägt `0.0.0-dev`, `cargo install` vom Repo meldet also diese Version.

## Resolution

Entschieden im Grilling am 2026-11-29.

- **Technik:** Inno Setup (nach [Techniken für einen Windows-Installer](04-installer-techniken.md)), Installation **pro Benutzer ohne Adminrechte**, Ziel `%LOCALAPPDATA%\Programs\Rusty Pomodoro Overlay\`.
- **Seiten:** Ordnerauswahl nur bei der Erstinstallation (`DisableDirPage=auto`). Zusätzliche Aufgabe **„Mit Windows starten“**, standardmäßig **aus**. Angehakt schreibt sie denselben Wert wie die App (`RustyPomodoroOverlay` unter `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, Pfad der installierten Exe in Anführungszeichen); nicht angehakt bleibt ein vorhandener Wert unangetastet.
- **Abschlussseite:** Kästchen „Rusty Pomodoro Overlay starten“, standardmäßig an. Läuft schon eine Instanz, greift der Mutex wie bei jedem zweiten Start.
- **Verknüpfungen:** genau eine im Startmenü direkt unter *Programme* (kein Ordner, keine Deinstallieren-Verknüpfung). Keine Desktop-Verknüpfung, auch kein Kästchen dafür.
- **Icon:** das App-Icon der Exe (für Verknüpfung, *Apps & Features* und `SetupIconFile`), entschieden in [App-Icon](08-app-icon.md).
- **Apps & Features:** Name „Rusty Pomodoro Overlay“, Herausgeber `ckroeger`, Link aufs GitHub-Repo, Version aus dem Tag.
- **Laufende Instanz:** `AppMutex=Local\rusty_pomodoro_overlay`, `CloseApplications=no`. Setup und Deinstaller melden, dass die App läuft, und warten (OK/Abbrechen), bis sie über *Beenden* geschlossen ist. Der Installer schließt nichts selbst.
- **Deinstallieren:** entfernt Programmordner und Startmenü-Verknüpfung vollständig und den `Run`-Wert **immer**, egal wer ihn gesetzt hat. `%USERPROFILE%\.rusty_pomodoro_overlay\` (Einstellungen, Themes, `absturz.txt`) **bleibt immer stehen**; das README nennt den Pfad zum Aufräumen von Hand.
- **Update:** feste `AppId` (GUID, nie ändern): gleicher Ordner, ein Eintrag in *Apps & Features*, die frühere Wahl bei „Mit Windows starten“ wird vorbelegt. Ältere Version über neuere ist ohne Warnung erlaubt.
- **Sprache:** Deutsch und Englisch, automatisch nach der Windows-Anzeigesprache, kein Dialog (`ShowLanguageDialog=no`), Deutsch als Rückfall. Eigene Texte (Aufgabe, Abschlusskästchen, Hinweis zur laufenden Instanz) in beiden Sprachen. Die App bleibt nur Deutsch.
- **Pipeline:** Skript `installer/rusty-pomodoro-overlay.iss`, Version per `iscc /DAppVersion=…`. Gebaut in **jedem** Lauf nach Release-Build und Größenprüfung; ohne Tag im Workflow-Artefakt neben der Exe. Im Tag-Lauf zusätzlicher Anhang `rusty-pomodoro-overlay-setup.exe` am Release-Entwurf, aufgeführt in `SHA256SUMS.txt`. Die nackte Exe bleibt Anhang (portabel).
- **Weitere Wege:** `cargo install --path .` bleibt als Weg aus dem Quelltext. README: zuerst Installer, dann Exe ohne Installer, dann `cargo install`. Wer zwei Exen hat, bekommt keine Sonderbehandlung (Mutex, Autostart zeigt auf die Exe, aus der er gesetzt wurde). Pfadhinweise (iGPU bevorzugen, Autostart) nennen zuerst `%LOCALAPPDATA%\Programs\Rusty Pomodoro Overlay\rusty-pomodoro-overlay.exe`. Die SPEC-Aussage „Verteilung: nur `cargo build`/`cargo install`. Kein Installer“ wird durch einen Verweis auf „Build und Auslieferung“ ersetzt.
- **Signieren:** vorerst unsigniert. README erklärt die SmartScreen-Warnung („Weitere Informationen → Trotzdem ausführen“) und das Prüfen mit `SHA256SUMS.txt`.
- **Im Test prüfen (Prüfliste):** `AppMutex` mit `Local\`-Präfix greift; der `Run`-Wert wird beim Deinstallieren auch dann entfernt, wenn die Aufgabe nicht angehakt war, ohne dass Setup einen leeren Wert anlegt (Einträge mit `Tasks:` gelten nur bei gewählter Aufgabe, daher ggf. `[Code]` mit `RegDeleteValue` in `CurUninstallStepChanged`).
- **Versionsnummer:** klärt [Beispiel-Theme](07-beispiel-theme.md).
- **Nicht in dieser Karte:** winget (später gewünscht), Microsoft Store, Signieren.
