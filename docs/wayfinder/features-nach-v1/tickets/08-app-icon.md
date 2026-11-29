---
title: App-Icon
labels: [wayfinder:prototype]
status: open
assignee:
blocked_by: []
---

# App-Icon

## Question

Wie sieht das App-Icon aus, und wie kommt es in die Exe? Bisher hat die Exe kein eingebettetes Icon (Explorer, Taskleiste, Alt+Tab zeigen das Standard-Symbol), das Tray-Icon wird zur Laufzeit gezeichnet (Kreis oder `tray_zeichen` in der Akzentfarbe, SPEC 7.6). Lehnt sich das App-Icon an den Tray-Kreis an oder ist es ein eigenes Motiv? Welche Größen enthält die `.ico` (16 bis 256 px), wie wird sie eingebettet (`build.rs` mit z. B. `winresource`/`embed-resource`, Wirkung auf Exe-Größe und `cargo tree -d`), bekommt das Einstellungsfenster dasselbe Fenstersymbol? Mit welcher Version wird es ausgeliefert (spätestens mit dem Installer)? Ergebnis: Entwürfe zum Vergleichen, gewähltes Motiv als Datei unter `assets/`, Verhalten für die SPEC.

## Kontext

- Fehlen festgestellt beim Grilling zu [Windows-Installer](05-windows-installer.md) (2026-11-29). Der Installer nimmt das App-Icon der Exe für Startmenü-Verknüpfung, *Apps & Features* und `SetupIconFile`.
- Tray-Icon und Akzentfarben: [SPEC.md](../../../../SPEC.md) Abschnitt 7.5/7.6.
- Größengrenze der Release-Exe: 7 MB (angehoben in [Beispiel-Theme](07-beispiel-theme.md)), geprüft von der [Build-Pipeline](03-build-pipeline.md).
- Spätestens mit v1.5.0: Die [GitHub Page mit Theme-Tutorial](09-theme-tutorial-page.md) nutzt das App-Icon als Logo und Favicon.
- Möglich, nicht festgelegt: ein Tomaten-Motiv passend zum Beispiel-Theme ([Aussehen von Tomate](12-aussehen-tomate.md)).
