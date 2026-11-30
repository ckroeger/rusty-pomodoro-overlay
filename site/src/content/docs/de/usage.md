---
title: Bedienung
description: Overlay, Tray-Icon und Menü von Rusty Pomodoro Overlay bedienen.
---

## Phasen und Zyklus

Ein Zyklus hat in der Voreinstellung vier *Fokusphasen* zu 25 Minuten. Nach jeder folgt eine kurze Pause von 5 Minuten, nach der letzten eine lange Pause von 15 Minuten. Danach beginnt der nächste Zyklus. Dauern und Fokusphasen pro Zyklus sind [Einstellungen](../settings/).

Jede Phase ist in einem von drei Zuständen:

- *läuft*: Die Zeit läuft ab.
- *angehalten*: Die Zeit steht.
- *bereit*: Die Phase hat noch nicht begonnen. Ist die vorige Phase abgelaufen, zeigt das Overlay bis zum Start die **Überzeit** als `+MM:SS`.

Läuft eine Phase ab, startet die nächste von selbst oder wartet als *bereit*, je nach *Pause automatisch starten* (Voreinstellung an) und *Fokus automatisch starten* (Voreinstellung aus).

Der Timer-Stand wird nicht gespeichert. Nach einem Neustart beginnt Fokusphase 1.

## Das Overlay

Von oben nach unten zeigt das Overlay die Zeit, das Phasenwort (*Fokus*, *Pause*, *Lange Pause*), einen Punkt je Fokusphase des Zyklus und einen Fortschrittsbalken. Angehaltene und bereite Phasen sind gedimmt.

| Bedienung | Wirkung |
|---|---|
| **Linksklick** | Starten, Anhalten, Fortsetzen |
| **Leertaste** | dasselbe, wenn das Overlay den Fokus hat (einmal hineinklicken) |
| **Ziehen** | verschiebt das Overlay; halb aus dem Bild gezogen, rutscht es zurück |
| **`Strg` + Mausrad** | Größe von 50 % bis 300 % in 10-%-Schritten |
| **Rechtsklick**, `Umschalt+F10` oder die Menütaste | öffnet das Menü |

Position und Größe bleiben nach einem Neustart erhalten. **Alt+F4** auf dem Overlay bewirkt absichtlich nichts: Beendet wird über *Beenden* im Menü.

## Das Tray-Icon

Das Tray-Icon ist ein Punkt (oder das [Tray-Zeichen](../themes/reference/#tray-zeichen) des Themes) in der Farbe der aktuellen Phase, gedimmt bei *angehalten* und *bereit*. Der Tooltip zeigt den Stand, z. B. `Fokus 3/4 · läuft · 12:34`. Links- und Rechtsklick öffnen das Menü.

## Das Menü

![Das offene Tray-Menü](../../../assets/screenshots/menue.png)

Tray-Icon und Rechtsklick aufs Overlay öffnen dasselbe Menü:

| Eintrag | Bedeutung |
|---|---|
| *Starten* / *Anhalten* / *Fortsetzen* | je nach Zustand |
| *Überspringen* | zur nächsten Phase; eine übersprungene Fokusphase zählt als erledigt |
| *Phase zurücksetzen* | dieselbe Phase von vorn, der Fortschritt im Zyklus bleibt |
| *Neu beginnen* | neuer Zyklus mit Fokusphase 1 |
| *Immer im Vordergrund* | Overlay über allen Fenstern |
| *Click-through* | Klicks gehen durchs Overlay; ausschalten dann über das Tray-Icon |
| *Overlay anzeigen* | ausgeblendet läuft der Timer weiter |
| *Ton* | Ton, wenn eine Phase abläuft |
| *Theme ▸* | Theme wählen, Theme-Ordner öffnen |
| *Einstellungen …* | Einstellungsfenster |
| *Beenden* | App beenden |

Einträge, die nichts ändern würden, sind ausgegraut. Es gibt keine Rückfragen. Hat die Einstellungsdatei einen Fehler, steht oben eine Zeile mit ⚠; ein Klick darauf öffnet die Datei.

## Wenn eine Phase abläuft

- Ein **Ton**: einer am Ende einer Fokusphase, einer am Ende einer Pause. Kein Ton, solange eine Vollbild-Anwendung oder eine Präsentation läuft.
- Das Overlay **blinkt** dreimal in der Farbe der neuen Phase (*Signal im Overlay*).
- Ist *Overlay bei Phasenwechsel einblenden* an, erscheint ein ausgeblendetes Overlay wieder.

Überspringen, Starten oder Zurücksetzen geben kein Signal.

## Grenzen

- Auf der dedizierten Grafikkarte eines Laptops mit zwei Grafikkarten ist der Hintergrund deckend, siehe [iGPU bevorzugen](../installation/#igpu-bevorzugen).
- *Bitte nicht stören* von Windows 11 wird nicht erkannt. Nur Vollbild-Anwendungen und Präsentationen schalten den Ton stumm.
- Der Timer-Stand wird nicht gespeichert.
