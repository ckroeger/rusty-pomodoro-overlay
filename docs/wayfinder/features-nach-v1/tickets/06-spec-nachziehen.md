---
title: SPEC für alle Versionen dieser Karte nachziehen
labels: [wayfinder:task]
status: closed
assignee: ckr
blocked_by: [01, 02, 03, 05, 07, 08, 09, 12]
---

# SPEC für alle Versionen dieser Karte nachziehen

## Question

Die Antworten aller Tickets dieser Karte in [SPEC.md](../../../../SPEC.md) einarbeiten: lebendes Dokument, Änderungen in die passenden Abschnitte, am Anfang eine Liste, welche Version was ändert, und ein neuer Abschnitt „Build und Auslieferung“ für Pipeline und Installer. Die Prüfliste (SPEC 13.2) um die neuen Punkte ergänzen. `docs/nach-v1.md` auf das reduzieren, was danach noch offen ist. Ergebnis: freigegebene SPEC, nach der jede Version der Karte ohne Rückfragen gebaut werden kann.

## Kontext

- Ziel und Reihenfolge der Versionen: [Karte](../map.md).

## Resolution

Erledigt und vom Nutzer freigegeben am 2026-11-30. [SPEC.md](../../../../SPEC.md) ist jetzt ein lebendes Dokument mit der Liste *Versionen* am Anfang (v1.0.0 bis v1.5.0, je Version Inhalt und betroffene Abschnitte); was später kommt, trägt im Text den Zusatz *(ab vX.Y.Z)*.

- Eingearbeitet: Theme-Editor (neu 7.7, dazu 2.2, 7.2, 8.5, 9, 10.4, 11), `tray-icon` 0.27 / `muda` 0.22 (2.2, 11.6), Beispiel-Theme *Tomate* statt `pipboy.toml` (2.3, 7.3, 8.1, 10.1), Größengrenze 7 MB und Version aus dem Tag (2.1), App-Icon (neu 2.4), Doku (12.1, README ab v1.5.0 in 12.2).
- Neuer Abschnitt 14 „Build und Auslieferung“: Wege zum Nutzer, Pipeline (`build.yml`), Version und Release, Inno-Installer, Projektseite (`seite.yml`, Aufbau, Screenshot-Checkliste).
- Tests: neue automatische Tests je Version (13.1); Prüfliste 13.2 aufgeteilt in Grundliste (v1.0.0) und Punkte *Je Version*.
- Ergänzt, weil kein Ticket es festlegte, mit Freigabe bestätigt: Theme-Änderungen auch beim *Beenden* und bei `WM_ENDSESSION` schreiben; Hand-Änderung bei offenem Editor gewinnt; `hintergrund` als `#RRGGBBAA`, sonst `#RRGGBB`, Hex groß; Kopie-Vorlage wie `tomate.toml`; Funktionszuschnitt `theme`/`themeordner`/`plattform::bild_waehlen`; Pipeline-Details (7 000 000 Byte, SemVer-Muster, `taiki-e/install-action`, `sha256sum`-Format, `rust-version = "1.92"`); Installer-Details (`{autopf}`, `{autoprograms}`, `uilanguage`, eigene Meldung „läuft noch“, `RegDeleteValue`); Seiten-Dateinamen, Referenztest, App-Link-URLs.
- [docs/nach-v1.md](../../../nach-v1.md) enthält nur noch Offenes: optionale Beispiel-Themes, winget, Layouts/Klänge je Theme, `LWA_ALPHA`, Signieren, SPDX/`cargo auditable`, englische App.
