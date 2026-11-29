---
title: GitHub Page mit Theme-Tutorial
labels: [wayfinder:grilling]
status: closed
assignee: ckr
blocked_by: [07]
---

# GitHub Page mit Theme-Tutorial

## Question

Wie sieht eine GitHub Page aus, die Schritt für Schritt erklärt, wie man ein eigenes Theme erstellt, auf Englisch und auf Deutsch? Zu klären: Wie wird sie gebaut (GitHub Pages aus `docs/` oder einem eigenen Branch, reines Markdown/Jekyll oder ein Generator wie mdBook, Bau und Veröffentlichung in der [Build-Pipeline](03-build-pipeline.md))? Wie werden die zwei Sprachen umgesetzt (getrennte Seiten, Umschalter, welche Sprache ist Standard)? Was steht drin: Weg über den Theme-Editor und/oder von Hand als TOML-Datei, Referenz aller Felder (SPEC 7.1), Bilder und Tray-Zeichen, das [Beispiel-Theme](07-beispiel-theme.md) als roter Faden, Screenshots? Wie bleibt die Seite mit der SPEC und der App in Einklang, und mit welcher Version erscheint sie? Verlinken README und App (Menü, Einstellungsfenster) auf die Seite? Ergebnis: Aufbau, Inhalt und Veröffentlichung, die in die SPEC übernommen werden können.

## Kontext

- Gewünscht beim Grilling zu [Beispiel-Theme](07-beispiel-theme.md) (2026-11-29). Der Nutzer möchte den Punkt in einem eigenen Grilling vertiefen.
- Theming in [SPEC.md](../../../../SPEC.md) Abschnitt 7, Theme-Editor in [Theme-Werte per Schieberegler](01-theme-schieberegler.md).
- Bisher gibt es nur README.md (SPEC 12), alles auf Deutsch.

## Resolution

Entschieden im Grilling am 2026-11-29.

- **Version:** v1.5.0, nach dem Installer. Die Seite setzt Theme-Editor (v1.1.0), *Tomate* (v1.2.0), Pipeline (v1.3.0) und Installer (v1.4.0) voraus. Das [App-Icon](08-app-icon.md) muss spätestens mit v1.5.0 kommen, es ist Logo und Favicon der Seite.
- **Umfang: Projektseite und Doku.** Start, Installation, Bedienung, Einstellungen, Themes (Tutorial, Referenz). Das README schrumpft auf Kurzbeschreibung, Link zur Seite und Bauen aus dem Quellcode; SPEC 12 wird entsprechend umgeschrieben. Jeder Text hat genau einen Ort.
- **Technik:** Astro Starlight im Ordner `site/`, npm mit eingechecktem `package-lock.json`, Node LTS. Adresse `https://ckroeger.github.io/rusty-pomodoro-overlay/`, keine eigene Domain.
- **Sprachen:** Englisch ist Standard unter `/`, Deutsch unter `/de/`, Umschalter von Starlight. Jede Seite gibt es zum Release in beiden Sprachen.
- **Deutsche App, englischer Text:** UI-Texte (kursiv) und Schlüssel (Code) stehen wörtlich wie in der App, beim ersten Vorkommen mit englischer Übersetzung in Klammern; die Referenz beschreibt jeden Schlüssel auf Englisch. Eine englische App ist nicht Teil dieser Karte.
- **Aufbau:**
  - *Start* (Vorlage „splash“): Logo, ein Satz zur App, großer Screenshot des Overlays mit *Tomate*, Buttons „Download“ (neuestes Release) und „Create a theme“, vier Kacheln: Overlay, Tray-Menü, Themes, Autostart.
  - *Installation*: Installer (empfohlen), nur die Exe, `cargo install`; Hinweis auf die SmartScreen-Warnung (unsigniert) mit „Trotzdem ausführen“; Deinstallieren und was bleibt (Datenordner).
  - *Usage*: Bedienung, Menü mit Screenshot.
  - *Settings*: Einstellungsfenster mit Screenshot, Einstellungsdatei, Referenz aller Schlüssel.
  - *Themes ▸ Tutorial*: Teil 1 im Theme-Editor (*Tomate* als eigenes Theme kopieren, z. B. *Meine Tomate*, dann Akzentfarben, Deckkraft, Schrift, Bild, Tray-Zeichen ändern, je mit Screenshot); Teil 2 dieselbe Datei im Texteditor, `tomate.toml` als kommentiertes Beispiel.
  - *Themes ▸ Reference*: alle Felder (SPEC 7.1), Hintergrundbild (7.5), Tray-Zeichen (7.6).
- **Aussehen:** Akzentfarbe der Seite ist das Tomatenrot aus *Tomate*, heller und dunkler Modus, App-Icon als Logo und Favicon, GitHub-Link oben rechts.
- **Screenshots:** von Hand mit dem Snipping Tool (zeigt die Durchsicht), ein Satz für beide Sprachen, PNG unter `site/src/assets/screenshots/`, ruhiger Desktop-Hintergrund, Overlay mit *Tomate*. Neu aufgenommen, wenn eine Version das Aussehen ändert. Die SPEC führt eine Checkliste der Bilder.
- **Veröffentlichung:** Die [Build-Pipeline](03-build-pipeline.md) baut die Seite bei jedem Push und PR nur zur Prüfung. Live geht sie bei `release: published` und per Handstart (`workflow_dispatch`). Pages-Quelle in den Repo-Einstellungen: „GitHub Actions“, kein Branch `gh-pages`.
- **Links aus der App:** zwei Links im Einstellungsfenster, geöffnet im Standardbrowser, beide auf die deutschen Seiten: im Theme-Editor „Anleitung: eigenes Theme erstellen“ (Tutorial), neben der Versionsanzeige „Projektseite“ (Start). Kein neuer Menüpunkt.
- **Einklang:** Die SPEC bleibt maßgeblich. Wer Verhalten, Felder oder Oberfläche ändert, passt im selben Commit beide Sprachfassungen an. Ein `cargo test` prüft, dass jeder Schlüssel, den die App in Theme-Dateien und in der Einstellungsdatei kennt, auf der englischen und der deutschen Referenzseite vorkommt.

Kein neuer Glossarbegriff, kein ADR. Nachtrag an [App-Icon](08-app-icon.md): spätestens v1.5.0.
