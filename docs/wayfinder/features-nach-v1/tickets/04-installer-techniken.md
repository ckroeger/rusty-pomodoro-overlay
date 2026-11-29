---
title: Techniken für einen Windows-Installer
labels: [wayfinder:research]
status: closed
assignee: ckr
blocked_by: []
---

# Techniken für einen Windows-Installer

## Question

Mit welcher Technik bekommt eine einzelne Rust-Exe (ca. 6,5 MB, keine weiteren Dateien) unter Windows 11 einen Installer? Kandidaten: MSI per WiX (auch über `cargo-wix`), Inno Setup, NSIS, MSIX, ein Paket für winget. Zu prüfen je Kandidat: Installation pro Benutzer **ohne Adminrechte** möglich? Startmenü-Eintrag, Eintrag unter *Apps & Features* mit Deinstallation, Update über eine ältere Version? Kann der Deinstaller den Autostart-Eintrag unter `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` entfernen und eine laufende Instanz beenden oder darauf hinweisen? Lässt er sich in GitHub Actions auf `windows-latest` bauen? Was bedeutet fehlendes Signieren (SmartScreen-Warnung) und was kostet Signieren? Lizenz und Aufwand. Ergebnis: Vergleich und Empfehlung mit Begründung.

## Kontext

- Die App legt Daten unter `%USERPROFILE%\.rusty_pomodoro_overlay\` ab (Einstellungen, Themes, `absturz.txt`), siehe [SPEC.md](../../../../SPEC.md).
- Autostart zeigt auf die Exe, aus der er eingeschaltet wurde (SPEC, Abschnitt 10.3 und Hinweise zum Bauen).
- Eine Instanz pro Benutzer über einen benannten Mutex.

## Resolution

Empfehlung: **Inno Setup**, Installation pro Benutzer ohne Admin, zunächst unsigniert. Inno deckt Startmenü, *Apps & Features*, Update über gleiche `AppId`, Entfernen des `Run`-Werts (`dontcreatekey uninsdeletevalue`) und die laufende Instanz (`AppMutex`) deklarativ ab und ist auf `windows-latest` vorinstalliert (6.7.1).

- MSI/WiX: kann einen einzelnen Registry-Wert beim Deinstallieren nur per Custom Action entfernen; WiX 7 verlangt OSMF-EULA. NSIS: alles von Hand, nicht auf dem Runner.
- MSIX: Signatur Pflicht, `HKCU`-Schreibzugriffe virtualisiert, Autostart über `Run` wirkt nicht.
- winget: Verteilweg, später mit `InstallerType: inno`. Portable ohne Startmenü-Eintrag.
- Signieren: Artifact Signing gibt es für Einzelpersonen nur in USA/Kanada. OV-Zertifikat ca. 300–500 US$/Jahr. Ohne Signatur warnt SmartScreen bei jeder neuen Version. Kostenloser Ausweg ohne Warnung wäre nur der Microsoft Store (MSIX).

Details, Vergleichstabelle und Quellen: [research/04-installer-techniken.md](../research/04-installer-techniken.md).
