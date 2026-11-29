---
title: Beispiel-Theme
labels: [wayfinder:grilling]
status: open
assignee:
blocked_by: [01]
---

# Beispiel-Theme

## Question

Nach dem Theme-Editor (v1.1.0) soll eine eigene Minor-Zwischenversion ein Beispiel-Theme liefern. Welche Versionsnummer bekommt sie, und wie verschieben sich die folgenden Versionen (z. B. Beispiel-Theme v1.2.0, Pipeline v1.3.0, Installer v1.4.0)? Wie sieht das Theme aus (Name, Farben, Schrift, Bild ja/nein und woher, Tray-Zeichen)? Wie kommt es zum Nutzer: als drittes eingebautes Theme (nicht änderbar, nur kopierbar) oder als Datei, die die App in den Theme-Ordner legt (wann: beim ersten Start, wenn der Ordner fehlt, auf Wunsch über einen Menüpunkt) oder die der Installer mitbringt? Was passiert, wenn der Nutzer die Datei ändert oder löscht? Ergebnis: Verhalten, das in die SPEC übernommen werden kann.

## Kontext

- Gewünscht beim Abschluss von [Theme-Werte per Schieberegler](01-theme-schieberegler.md) (2026-11-29).
- Theming in [SPEC.md](../../../../SPEC.md) Abschnitt 7, Beispiel `pipboy.toml` in 7.3. Eingebettete Dateien in 2.3.
- Der Installer ([Windows-Installer](05-windows-installer.md)) könnte Dateien mitbringen.
