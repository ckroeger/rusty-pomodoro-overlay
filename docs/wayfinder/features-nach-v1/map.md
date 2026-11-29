---
title: Features nach v1
labels: [wayfinder:map]
status: open
---

# Features nach v1

## Destination

Jede der vier Versionen ist in [SPEC.md](../../../SPEC.md) so ausgearbeitet, dass ein Agent oder du sie **ohne Rückfragen** bauen kann. Die Reihenfolge steht fest:

| Version | Inhalt |
|---|---|
| v1.1.0 | Theme-Werte per Schieberegler |
| v1.1.1 | Update auf `tray-icon` 0.27 / `muda` 0.22 |
| v1.2.0 | Build-Pipeline (Test, Build) |
| v1.3.0 | Windows-Installer |

`SPEC.md` bleibt ein **lebendes Dokument**: Sie beschreibt immer den aktuellen Stand, Änderungen werden in die passenden Abschnitte eingearbeitet, am Anfang steht eine kurze Liste, welche Version was geändert hat. Pipeline und Installer bekommen einen Abschnitt „Build und Auslieferung“.

## Notes

- Domäne: persönliches Desktop-Tool, Rust, Windows 11, v1 fertig (Tag `v1.0.0`). Begriffe siehe [GLOSSARY.md](../../../GLOSSARY.md). Ausgangspunkt sind [SPEC.md](../../../SPEC.md) und [docs/nach-v1.md](../../nach-v1.md).
- Sprache: Deutsch. Beim Grilling **immer nur eine Frage pro Nachricht**.
- Skills pro Session: `grilling` + `domain-modeling` (Glossar inline pflegen); `research` für Research-Tickets; `prototype` für Prototyp-Tickets.
- Planung, keine Umsetzung: Die Karte liefert SPEC-Text, keinen App-Code.
- **Tracker = lokales Markdown** im git-Repo, wie bei der Karte [Spec für Rusty Pomodoro Overlay](../pomodoro-overlay-spec/map.md):
  - Karte: diese Datei. Tickets: `tickets/NN-<slug>.md`; die Nummer `NN` ist die ID.
  - Frontmatter je Ticket: `title`, `labels` (`wayfinder:<type>`), `status` (`open`/`closed`), `assignee` (leer = nicht geclaimt; Claim = `ckr` eintragen, **vor** jeder Arbeit), `blocked_by` (Liste von Ticket-IDs).
  - Frontier = `status: open`, `assignee` leer, alle `blocked_by` geschlossen. Reihenfolge = Ticket-Nummer.
  - Auflösung: Abschnitt `## Resolution` ans Ticket anhängen, `status: closed`, eine Zeile unter *Decisions so far*.
  - Research-Ergebnisse liegen unter `research/`, verlinkt aus dem Ticket.
  - Prototypen sind Wegwerf-Code auf einem eigenen Branch `prototype/<NN>-<slug>` (nie auf `main`), verlinkt aus dem Ticket.

## Decisions so far

<!-- eine Zeile pro geschlossenem Ticket: [Titel](link): Kern der Antwort -->
- [Was ändert sich mit tray-icon 0.27 / muda 0.22?](tickets/02-tray-icon-muda-update.md): Eine Codezeile (`MenuEvent::set_event_handler` erwartet den Closure in `Arc::new`), sonst gleiche API, gleiche doppelte Crates, Exe 2 KB kleiner, Rust ab 1.92. Behebt einen dauerhaft laufenden 15-ms-Timer nach dem Überfahren des Tray-Icons. Keine eigene Entscheidung nötig; am echten Tray noch zu prüfen.
- [Techniken für einen Windows-Installer](tickets/04-installer-techniken.md): Empfehlung Inno Setup (pro Benutzer ohne Admin, entfernt den `Run`-Wert beim Deinstallieren, `AppMutex` erkennt die laufende Instanz, auf `windows-latest` vorinstalliert). MSI braucht dafür eine Custom Action, MSIX bricht den `Run`-Autostart. Signieren vorerst nicht (Artifact Signing nur USA/Kanada für Einzelpersonen); ohne Warnung und kostenlos ginge nur der Microsoft Store mit MSIX.

## Not yet specified

- **Ablauf für Releases:** Version in `Cargo.toml` setzen, taggen, ggf. Release auf GitHub. Hängt davon ab, was die [Build-Pipeline](tickets/03-build-pipeline.md) übernimmt.

## Out of scope

- Linux und macOS: weiterhin nur Windows.
- Statistiken, Aufgabenlisten, Synchronisierung: nicht Teil dieser vier Versionen.
- Frei gestaltbare Overlay-Layouts und Klänge je Theme: weiter für später gewünscht, aber nicht in v1.1.0 bis v1.3.0.
