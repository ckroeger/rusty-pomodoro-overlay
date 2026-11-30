---
title: Features nach v1
labels: [wayfinder:map]
status: open
---

# Features nach v1

## Destination

Jede Version ist in [SPEC.md](../../../SPEC.md) so ausgearbeitet, dass ein Agent oder du sie **ohne Rückfragen** bauen kann. Reihenfolge und Nummern stehen fest:

| Version | Inhalt |
|---|---|
| v1.1.0 | Theme-Editor im Einstellungsfenster |
| v1.1.1 | Update auf `tray-icon` 0.27 / `muda` 0.22 |
| v1.2.0 | Beispiel-Theme *Tomate* |
| v1.3.0 | Build-Pipeline (Test, Build) |
| v1.3.1 | App-Icon |
| v1.4.0 | Windows-Installer |
| v1.5.0 | GitHub Page mit Theme-Tutorial (Englisch, Deutsch) |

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
- [Theme-Werte per Schieberegler](tickets/01-theme-schieberegler.md): Vollständiger Theme-Editor im Einstellungsfenster (Farben, Deckkraft-Regler, Schrift, Bild, Tray-Zeichen, Name). Eingebaute Themes gesperrt, „Als eigenes Theme kopieren“ mit Namensabfrage und eindeutigem Namen. Schreiben mit `toml_edit` nach 1 s Ruhe. Bild wird in den Theme-Ordner kopiert. Kein Löschen, keine einheitliche Deckkraft.
- [Techniken für einen Windows-Installer](tickets/04-installer-techniken.md): Empfehlung Inno Setup (pro Benutzer ohne Admin, entfernt den `Run`-Wert beim Deinstallieren, `AppMutex` erkennt die laufende Instanz, auf `windows-latest` vorinstalliert). MSI braucht dafür eine Custom Action, MSIX bricht den `Run`-Autostart. Signieren vorerst nicht (Artifact Signing nur USA/Kanada für Einzelpersonen); ohne Warnung und kostenlos ginge nur der Microsoft Store mit MSIX.
- [Build-Pipeline](tickets/03-build-pipeline.md): GitHub Actions auf `windows-latest` bei Push, PR, Handstart und Tag. Prüft fmt, clippy (`-D warnings`), Tests, Release-Build, Größe, doppelte Crates, `cargo audit` (bricht nur beim Tag ab). Das Tag ist die einzige Quelle der Version (`main` trägt `0.0.0-dev`), ergibt ein Release-Draft mit Exe, CycloneDX-SBOM und Prüfsummen.
- [Windows-Installer](tickets/05-windows-installer.md): Inno Setup pro Benutzer ohne Admin nach `%LOCALAPPDATA%\Programs\`, Kästchen „Mit Windows starten“ (aus) und „starten“ (an), nur Startmenü-Verknüpfung. `AppMutex` wartet auf das Beenden, Deinstallieren entfernt immer den `Run`-Wert, der Datenordner bleibt. Feste `AppId`, Deutsch/Englisch automatisch, unsigniert. Jeder Pipeline-Lauf baut ihn, das Tag hängt `rusty-pomodoro-overlay-setup.exe` ans Release; `cargo install` bleibt.
- [Beispiel-Theme](tickets/07-beispiel-theme.md): v1.2.0. *Tomate* als eigenes Theme (`tomate.toml` + Muster-PNG eingebettet), die App schreibt es nur, wenn sie beim Start den Theme-Ordner anlegt; aktiv bleibt *Dunkel*. Größengrenze der Exe steigt auf 7 MB, `tomate.toml` ersetzt `pipboy.toml` in SPEC 7.3. Werte kommen aus dem Prototyp.
- [GitHub Page mit Theme-Tutorial](tickets/09-theme-tutorial-page.md): v1.5.0. Astro Starlight in `site/`, Englisch unter `/`, Deutsch unter `/de/`. Projektseite und ganze Doku (Start, Installation, Bedienung, Einstellungen, Theme-Tutorial mit *Tomate*, Referenz), README schrumpft. Screenshots von Hand, live bei `release: published`, zwei Links aus dem Einstellungsfenster, `cargo test` prüft die Schlüssel auf beiden Referenzseiten.
- [App-Icon](tickets/08-app-icon.md): v1.3.1. Rostfarbenes Zahnrad mit Zifferblatt und roter Fokus-Torte, eigene vereinfachte Zeichnung für 16–24 px, `.ico` mit 8 Größen. Einmalig erzeugt von `examples/app_icon_erzeugen.rs` (`vello_cpu`, `image`), eingecheckt mit `app-icon-256.png`. `build.rs` mit `winresource` (ohne Standard-Features) bettet Icon und VERSIONINFO ein, ohne SDK bricht der Build ab. `with_icon` am Haupt-Viewport verdrängt das egui-Logo, Tray-Icon bleibt.
- [Aussehen von Tomate](tickets/12-aussehen-tomate.md): Entwurf C „Beet“: dunkles Blattgrün 85 % mit Ranken-Muster (eigenes PNG, 13 KB), Fokus tomatenrot, kurze Pause blattgrün, lange Pause sonnengelb, JetBrains Mono, 🍅 als Tray-Zeichen (taugt als Kontur). Fertig in `assets/tomate.toml` und `assets/tomate.png`.
- [SPEC für alle Versionen dieser Karte nachziehen](tickets/06-spec-nachziehen.md): Freigegeben am 2026-11-30. SPEC als lebendes Dokument mit Versionsliste und Zusatz *(ab vX.Y.Z)*, neuer Theme-Editor-Abschnitt 7.7, App-Icon 2.4, Abschnitt 14 „Build und Auslieferung“ (Pipeline, Release, Installer, Projektseite), Prüfliste je Version. `docs/nach-v1.md` hält nur noch Offenes.

## Not yet specified

- Derzeit nichts: Die SPEC ist für alle Versionen freigegeben, offen sind nur die optionalen Tickets.
- Optionale Tickets ([Beispiel-Theme Terminal](tickets/10-beispiel-theme-terminal.md), [Beispiel-Theme Natur](tickets/11-beispiel-theme-natur.md), [Pip-Boy-Theme](tickets/13-pipboy-theme.md)) blockieren das Nachziehen der SPEC nicht; ein Ja wird nachträglich eingearbeitet.

## Out of scope

- Linux und macOS: weiterhin nur Windows.
- Statistiken, Aufgabenlisten, Synchronisierung: nicht Teil dieser Versionen.
- Frei gestaltbare Overlay-Layouts und Klänge je Theme: weiter für später gewünscht, aber nicht in den Versionen dieser Karte.
- Einheitliche Deckkraft des ganzen Fensters (`LWA_ALPHA`): auf dem eigenen Rechner nicht nötig, macht die Ziffern schlechter lesbar. Falls später für einen Laptop mit dGPU nötig, als Einstellung, nicht als Theme-Feld ([Theme-Werte per Schieberegler](tickets/01-theme-schieberegler.md)).
- Themes im Einstellungsfenster löschen: geht im Explorer ([Theme-Werte per Schieberegler](tickets/01-theme-schieberegler.md)).
- Englische App (Menü, Einstellungsfenster): Die Seite erklärt die deutschen Begriffe auf Englisch; eine übersetzte App wäre ein eigenes Vorhaben ([GitHub Page mit Theme-Tutorial](tickets/09-theme-tutorial-page.md)).
- winget und Microsoft Store: winget später gewünscht (kann auf denselben Inno-Installer zeigen), Signieren vorerst nicht ([Windows-Installer](tickets/05-windows-installer.md)).
