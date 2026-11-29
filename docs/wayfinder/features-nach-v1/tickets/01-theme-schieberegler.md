---
title: Theme-Werte per Schieberegler
labels: [wayfinder:grilling]
status: open
assignee:
blocked_by: []
---

# Theme-Werte per Schieberegler

## Question

Wie genau stellt man in v1.1.0 Theme-Werte per Schieberegler im Einstellungsfenster ein? Welche Werte bekommen einen Regler (nur die Deckkraft von `hintergrund` oder auch Farben)? Was passiert bei den eingebauten Themes *Dunkel*/*Hell*, die nicht änderbar sind (SPEC 7.2): Regler ausgegraut, beim Ziehen eine Kopie als eigenes Theme anlegen, oder ein Wert in der Einstellungsdatei, der das Theme überlagert? Wie wird in die Theme-Datei geschrieben (mit `toml_edit` wie die Einstellungsdatei: Kommentare bleiben, atomar, verzögert beim Ziehen)? Wird zusätzlich die einheitliche Deckkraft des ganzen Fensters (`LWA_ALPHA` aus dem Spike, auch die Ziffern werden durchsichtig) gebraucht? Ergebnis: Verhalten, das in SPEC übernommen werden kann.

## Kontext

- Offene Fragen und Anlass in [docs/nach-v1.md](../../../nach-v1.md), Abschnitt „Theme-Werte per Schieberegler einstellen“.
- Theming in [SPEC.md](../../../../SPEC.md) Abschnitt 7, Einstellungsfenster und Schreiben der Einstellungsdatei ebenda.
- Aus der ersten Karte: [Theming](../../pomodoro-overlay-spec/tickets/07-theming.md) und [Einstellungen und Speichern](../../pomodoro-overlay-spec/tickets/08-einstellungen.md). Die einheitliche Deckkraft geht laut [Overlay-Spike](../../pomodoro-overlay-spec/tickets/02-overlay-spike.md) als einzige auch auf der dGPU von Hybrid-Laptops.
