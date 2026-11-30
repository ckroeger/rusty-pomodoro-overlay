---
title: Theme-Referenz
description: Alle Felder einer Theme-Datei, die eingebauten Themes, Hintergrundbilder und Tray-Zeichen.
---

## Theme-Dateien

Eigene Themes sind TOML-Dateien im Theme-Ordner:

```
%USERPROFILE%\.rusty_pomodoro_overlay\themes\
```

- Jede Datei `*.toml` ist ein Theme. Ihr Dateiname ohne `.toml` ist der Schlüssel des Themes, den die Einstellung `theme` speichert (`tomate` für `tomate.toml`).
- Die Schlüssel `dunkel` und `hell` sind für die eingebauten Themes reserviert. Eine Datei mit einem dieser Namen steht ausgegraut im Menü, mit dem Zusatz `(Name reserviert)`.
- Ein **fehlendes** Feld übernimmt den Wert aus *Dunkel*. Ein **ungültiges** oder **unbekanntes** Feld wird ignoriert, dann gilt ebenfalls der Wert aus *Dunkel*. Der Theme-Editor markiert ungültige Werte mit ⚠.
- Die App prüft den Ordner jede Sekunde. Änderungen im Texteditor wirken innerhalb von etwa einer Sekunde.
- Eine Datei mit Syntaxfehler steht ausgegraut mit der Zeilennummer im Menü, z. B. `tomate (Fehler in Zeile 4)`. Ist sie das aktive Theme, gilt *Dunkel*, bis die Datei repariert ist.

## Felder

| Feld | Typ | Bedeutung |
|---|---|---|
| `name` | Text, optional | Name im Menü; fehlt er, gilt der Dateiname ohne `.toml` |
| `schrift` | `"ubuntu"`, `"inter"` oder `"jetbrains_mono"` | Schrift für Zeit und Phasenwort |
| `fokus` | Farbe | Akzentfarbe der Fokusphase |
| `kurze_pause` | Farbe | Akzentfarbe der kurzen Pause |
| `lange_pause` | Farbe | Akzentfarbe der langen Pause |
| `hintergrund` | Farbe mit Deckkraft | Fläche des Overlays |
| `vordergrund` | Farbe | Zeit, volle Zyklus-Punkte, Symbole |
| `gedaempft` | Farbe | leere Zyklus-Punkte, Spur des Fortschrittsbalkens |
| `bild` | Pfad, optional | Hintergrundbild, JPG oder PNG, relativ zur Theme-Datei |
| `tray_zeichen` | Text, optional | ein Zeichen im Tray statt des Punkts |

- **Farben** stehen als `"#RRGGBB"` oder `"#RRGGBBAA"`. Nur `hintergrund` nutzt den Alphakanal `AA`: Er ist die Deckkraft des Overlays, z. B. `"#1E1E1ED9"` = 85 %. Die anderen Farben sind immer deckend, ein Alphakanal wird dort ignoriert.
- Die **Akzentfarbe** der aktuellen Phase färbt Phasenwort, Füllung des Fortschrittsbalkens, Ring um den aktuellen Zyklus-Punkt, das Aufblinken beim Ablauf einer Phase und das Tray-Icon.
- **Gedimmt** (*angehalten* oder *bereit*) heißt: Die Farbe wird zu 50 % mit der Hintergrundfarbe gemischt, gleich für alle Themes.
- Layout und Größe gehören nicht zum Theme. Die Schrift ist nur aus den drei eingebauten wählbar.

## Eingebaute Themes

*Dunkel* und *Hell* sind eingebaut, nicht änderbar, ohne Bild und mit dem Punkt im Tray. *Dunkel* ist die Voreinstellung. Die App folgt nicht dem Hell- oder Dunkelmodus von Windows.

| Feld | Dunkel | Hell |
|---|---|---|
| `hintergrund` | `#1E1E1ED9` (85 %) | `#F5F5F5E6` (90 %) |
| `vordergrund` | `#F0F0F0` | `#202020` |
| `gedaempft` | `#5A5A5A` | `#B0B0B0` |
| `fokus` | `#E5534B` | `#C62828` |
| `kurze_pause` | `#4CAF50` | `#2E7D32` |
| `lange_pause` | `#42A5F5` | `#1565C0` |
| `schrift` | `ubuntu` | `ubuntu` |

Wer eins ändern will, kopiert es im Theme-Editor, siehe [Anleitung](../tutorial/).

Das Beispiel-Theme *Tomate* ist eine gewöhnliche Theme-Datei; die [Anleitung](../tutorial/#teil-2-dasselbe-theme-als-datei) zeigt sie vollständig.

## Hintergrundbild

- Das Bild **ersetzt** die Hintergrundfarbe. Die Deckkraft von `hintergrund` gilt für das Bild, bei PNG wird sie mit dem eigenen Alphakanal des Bildes multipliziert.
- Es **füllt** das Overlay: proportional skaliert, bis die ganze Fläche bedeckt ist, und mittig beschnitten. Es wird nie verzerrt.
- Große Bilder werden beim Laden verkleinert. Bis das Bild bereit ist, gilt die Hintergrundfarbe.
- Fehlt das Bild oder lässt es sich nicht lesen, bleibt das Theme mit der Hintergrundfarbe nutzbar, und das Menü zeigt z. B. `Tomate (Bild fehlt)`.
- *Bild wählen …* im Theme-Editor kopiert das Bild in den Theme-Ordner. Liegt dort schon eine andere Datei gleichen Namens, wird hochgezählt: `foto.jpg` → `foto-2.jpg`.

## Tray-Zeichen

- Ohne `tray_zeichen` ist das Tray-Icon ein gefüllter Punkt in der Akzentfarbe.
- Mit `tray_zeichen` zeigt es dieses Zeichen, **einfarbig** in der Akzentfarbe. Farbige Emoji verlieren ihre Farben, nur der Umriss bleibt. Der Umriss kommt aus den Windows-Schriften *Segoe UI Symbol* oder *Segoe UI Emoji*.
- Es muss **ein** Unicode-Zeichen sein. Ein Variantenselektor am Ende (U+FE0E, U+FE0F) wird ignoriert. Folgen aus mehreren Zeichen sind nicht darstellbar: Hautfarben (👍🏽), verbundene Emoji (👨‍💻), Flaggen und Tastenkappen. Dann, bei leerem Feld und bei einem Zeichen, das keine der beiden Schriften kennt, gilt der Punkt. Der Theme-Editor zeigt *⚠ nicht darstellbar, Kreis wird verwendet*.
- Bei *angehalten* und *bereit* ist das Icon gedimmt, wie das Overlay.
