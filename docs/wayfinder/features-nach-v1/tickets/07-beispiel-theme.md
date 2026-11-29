---
title: Beispiel-Theme
labels: [wayfinder:grilling]
status: closed
assignee: ckr
blocked_by: [01]
---

# Beispiel-Theme

## Question

Nach dem Theme-Editor (v1.1.0) soll eine eigene Minor-Zwischenversion ein Beispiel-Theme liefern. Welche Versionsnummer bekommt sie, und wie verschieben sich die folgenden Versionen (z. B. Beispiel-Theme v1.2.0, Pipeline v1.3.0, Installer v1.4.0)? Wie sieht das Theme aus (Name, Farben, Schrift, Bild ja/nein und woher, Tray-Zeichen)? Wie kommt es zum Nutzer: als drittes eingebautes Theme (nicht änderbar, nur kopierbar) oder als Datei, die die App in den Theme-Ordner legt (wann: beim ersten Start, wenn der Ordner fehlt, auf Wunsch über einen Menüpunkt) oder die der Installer mitbringt? Was passiert, wenn der Nutzer die Datei ändert oder löscht? Ergebnis: Verhalten, das in die SPEC übernommen werden kann.

## Kontext

- Gewünscht beim Abschluss von [Theme-Werte per Schieberegler](01-theme-schieberegler.md) (2026-11-29).
- Theming in [SPEC.md](../../../../SPEC.md) Abschnitt 7, Beispiel `pipboy.toml` in 7.3. Eingebettete Dateien in 2.3.
- Der Installer ([Windows-Installer](05-windows-installer.md)) könnte Dateien mitbringen.

## Resolution

Entschieden im Grilling am 2026-11-29.

- **Version:** v1.2.0. Danach Build-Pipeline v1.3.0 und Windows-Installer v1.4.0. Die Nummern für Tutorial-Seite und App-Icon klären deren Tickets.
- **Auslieferung als Datei, kein drittes eingebautes Theme:** `tomate.toml` und `tomate.png` sind eingebettet (SPEC 2.3). **Fehlt beim Start der Theme-Ordner**, legt die App ihn an und schreibt zuerst `tomate.png`, dann `tomate.toml` atomar über `tomate.toml.tmp`. Danach ist *Tomate* ein gewöhnliches eigenes Theme: im Theme-Editor änderbar. Gelöschte Datei bleibt weg (der Ordner existiert ja), ein gelöschter Ordner bringt sie beim nächsten Start zurück. Kein Menüpunkt zum Nachholen. Fehler beim Anlegen werden still übergangen, kein zweiter Versuch.
- **Aktiv bleibt *Dunkel*:** *Tomate* steht nur zur Auswahl (Menü *Theme ▸*, *Aussehen*).
- **Rahmen für das Aussehen:** Name *Tomate*, Schlüssel `tomate`, Fokus tomatenrot, kurze Pause blattgrün, Tray-Zeichen 🍅 (falls als Kontur untauglich, ein anderes Zeichen), selbst gemachtes Muster-PNG unter 20 KB (Lizenz eigen), alle Felder gesetzt und kurz kommentiert. Die genauen Werte und die Datei unter `assets/` liefert [Aussehen von Tomate](12-aussehen-tomate.md).
- **Größengrenze der Release-Exe steigt auf 7 MB** (SPEC 2.1 und [Build-Pipeline](03-build-pipeline.md)); vorher blieben nur etwa 17 KB Luft.
- **SPEC:** `tomate.toml` ersetzt `pipboy.toml` als Beispiel in 7.3 (fremde Marke). Hinweis in der Versionsliste: Wer schon einen Theme-Ordner hat, löscht oder benennt ihn um, um das Beispiel zu bekommen.

Glossar: *Beispiel-Theme* neu; *Eigenes Theme* heißt jetzt „Theme als Datei im Theme-Ordner“ (nicht mehr „vom Nutzer angelegt“), *Eingebautes Theme* „in die App eingebaut“. Neue Tickets: [GitHub Page mit Theme-Tutorial](09-theme-tutorial-page.md), [Aussehen von Tomate](12-aussehen-tomate.md), optional [Beispiel-Theme Terminal](10-beispiel-theme-terminal.md), [Beispiel-Theme Natur](11-beispiel-theme-natur.md), [Pip-Boy-Theme](13-pipboy-theme.md).
