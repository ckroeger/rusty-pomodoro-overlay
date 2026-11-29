---
title: Windows-Installer
labels: [wayfinder:grilling]
status: open
assignee:
blocked_by: [03, 04]
---

# Windows-Installer

## Question

Wie sieht der Windows-Installer für v1.3.0 aus? Welche Technik (nach dem Vergleich in [Techniken für einen Windows-Installer](04-installer-techniken.md)), Installation pro Benutzer oder für alle, Installationsort, Startmenü-Eintrag, Autostart als Option im Installer oder weiter nur im Einstellungsfenster? Was passiert beim Deinstallieren mit Autostart-Eintrag, Einstellungen und Themes unter `%USERPROFILE%\.rusty_pomodoro_overlay\`, und mit einer laufenden Instanz? Wie verhält sich ein Update über eine ältere Version? Wird er in der [Build-Pipeline](03-build-pipeline.md) gebaut und dem Release beigelegt? Bleibt `cargo install` als zweiter Weg? Ergebnis: Verhalten für die SPEC, inklusive Änderung der bisherigen Aussage „kein Installer“.

## Kontext

- In v1 war die Verteilung ausdrücklich nur `cargo build` / `cargo install` ([SPEC.md](../../../../SPEC.md), Out of scope der [ersten Karte](../../pomodoro-overlay-spec/map.md)).
- Autostart über `HKCU\…\Run`, zeigt auf die Exe, aus der er eingeschaltet wurde.
- Aus [Build-Pipeline](03-build-pipeline.md): Release-Drafts mit Exe, SBOM und `SHA256SUMS.txt` entstehen per Tag auf GitHub Actions (`windows-latest`). `Cargo.toml` auf `main` trägt `0.0.0-dev`, `cargo install` vom Repo meldet also diese Version.
