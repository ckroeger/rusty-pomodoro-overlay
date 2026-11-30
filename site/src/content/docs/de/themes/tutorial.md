---
title: Eigenes Theme erstellen
description: Schritt für Schritt zum eigenen Theme, erst im Theme-Editor, dann als TOML-Datei.
---

In dieser Anleitung machst du aus dem Beispiel-Theme *Tomate* dein eigenes Theme *Meine Tomate*. Teil 1 nutzt den Theme-Editor im Einstellungsfenster, Teil 2 dieselbe Datei im Texteditor. Jedes Feld steht in der [Theme-Referenz](../reference/).

:::note
*Tomate* kommt mit der App: Beim ersten Start schreibt sie es in den Theme-Ordner `%USERPROFILE%\.rusty_pomodoro_overlay\themes\`. Das geschieht nur, wenn es diesen Ordner noch nicht gab. Fehlt *Tomate*, den Theme-Ordner umbenennen oder löschen und die App neu starten, oder die Anleitung mit einer Kopie von *Dunkel* nachmachen.
:::

## Teil 1: der Theme-Editor

### Tomate kopieren

1. Das Menü öffnen (Rechtsklick aufs Overlay oder Klick aufs Tray-Icon) und *Einstellungen …* wählen.
2. Unter *Aussehen* in der Liste neben *Theme* das Theme *Tomate* wählen.
3. Auf *Als eigenes Theme kopieren* klicken. Es erscheint eine Zeile *Name*, vorbelegt mit „Tomate Kopie“.
4. `Meine Tomate` eintippen und auf *Anlegen* klicken.

![Die Kopierzeile mit dem Namen Meine Tomate](../../../../assets/screenshots/tutorial-kopieren.png)

Die App schreibt `meine-tomate.toml` in den Theme-Ordner und macht es zum aktiven Theme. Der Dateiname kommt aus dem Namen: Kleinbuchstaben, Umlaute ausgeschrieben, alles andere wird `-`. Ist der Name schon vergeben, bleibt *Anlegen* gesperrt und *⚠ Name schon vergeben* erscheint.

Die eingebauten Themes *Dunkel* und *Hell* lassen sich nicht ändern: Ihre Felder sind unter *Eingebautes Theme – nicht änderbar* ausgegraut. Kopieren geht mit jedem Theme.

Jede Änderung unten zeigt das Overlay sofort. In die Datei schreibt die App etwa eine Sekunde nach der letzten Änderung und beim Schließen des Fensters.

### Akzentfarben

*Fokus*, *Kurze Pause* und *Lange Pause* sind die Akzentfarben der drei Phasen. Sie färben das Phasenwort, den Fortschrittsbalken, den Ring um den aktuellen Punkt, das Aufblinken und das Tray-Icon.

Auf den Farbknopf neben *Fokus* klicken und eine neue Farbe wählen. Daneben steht der Hex-Wert `#RRGGBB`.

![Der offene Farbknopf bei Fokus](../../../../assets/screenshots/tutorial-farben.png)

*Hintergrund* ist die Fläche des Overlays, *Vordergrund* die Zeit, volle Punkte und Symbole, *Gedämpft* die leeren Punkte und die Spur des Balkens.

### Deckkraft

*Deckkraft* bestimmt, wie deckend der Hintergrund ist, von 0 % (ganz durchsichtig) bis 100 %. *Tomate* hat 85 %. Die Ziffern bleiben immer deckend.

![Der Deckkraft-Regler und das Overlay daneben](../../../../assets/screenshots/tutorial-deckkraft.png)

:::caution
Bleibt der Hintergrund bei jeder Deckkraft deckend, läuft die App auf der dedizierten Grafikkarte deines Laptops. Siehe [iGPU bevorzugen](../../installation/#igpu-bevorzugen).
:::

### Schrift

*Schrift* bietet *Ubuntu*, *Inter* und *JetBrains Mono* für Zeit und Phasenwort. Alle drei haben gleich breite Ziffern, die Zeit zappelt also nicht.

![Die offene Schriftauswahl](../../../../assets/screenshots/tutorial-schrift.png)

### Hintergrundbild

Neben *Bild* auf *Bild wählen …* klicken und ein JPG oder PNG wählen. Die App kopiert es in den Theme-Ordner und zeigt den Dateinamen. Das Bild füllt das Overlay und wird mittig beschnitten. Die Deckkraft gilt auch für das Bild.

![Das Feld Bild mit gewähltem Bild und das Overlay](../../../../assets/screenshots/tutorial-bild.png)

✕ entfernt das Bild aus dem Theme, die Datei bleibt im Theme-Ordner liegen. *Meine Tomate* beginnt mit dem Rankenmuster `tomate.png` von *Tomate*.

### Tray-Zeichen

*Tray-Zeichen* ersetzt den Punkt im Tray durch ein einzelnes Zeichen, einfarbig in der Akzentfarbe der Phase. *Tomate* hat 🍅. Probier ☕ oder ★. Die Emoji-Leiste von Windows (`Win` + `.`) funktioniert im Feld.

![Das Feld Tray-Zeichen und das Tray-Icon](../../../../assets/screenshots/tutorial-tray.png)

Lässt sich das Zeichen nicht darstellen (z. B. 👍🏽 oder 👨‍💻, die aus mehreren Zeichen bestehen), erscheint *⚠ nicht darstellbar, Kreis wird verwendet*, und im Tray steht der Punkt.

### Fertig

Dein Theme ist fertig und aktiv. Im Menü steht es unter *Theme ▸*.

![Das Overlay mit Meine Tomate](../../../../assets/screenshots/tutorial-ergebnis.png)

*Name* im Editor benennt das Theme im Menü um, der Dateiname bleibt. Gelöscht wird ein Theme, indem du seine Datei im Explorer löschst.

## Teil 2: dasselbe Theme als Datei

Jedes Theme ist eine kleine TOML-Datei. Im Einstellungsfenster oder unter *Theme ▸* auf *Theme-Ordner öffnen* klicken und `meine-tomate.toml` im Texteditor öffnen. Als Kopie von *Tomate* trägt sie noch alle Kommentare:

```toml
# Beispiel-Theme „Tomate“ – Rusty Pomodoro Overlay
# Diese Datei ist ein gewöhnliches eigenes Theme: Du kannst sie hier oder im
# Einstellungsfenster (Aussehen) ändern. Fehlt ein Feld, gilt der Wert aus „Dunkel“.
# Farben als "#RRGGBB"; nur beim Hintergrund zählt "#RRGGBBAA" (AA = Deckkraft).

# Name im Menü Theme ▸
name = "Meine Tomate"

# Schrift für Zeit und Phasenwort: "ubuntu", "inter" oder "jetbrains_mono"
schrift = "jetbrains_mono"

# Akzentfarben je Phase (Phasenwort, Balken, Ring, Aufblinken, Tray-Icon)
fokus = "#F2553A"        # tomatenrot
kurze_pause = "#8BD45B"  # blattgrün
lange_pause = "#E8C547"  # sonnengelb

# Fläche des Overlays: dunkles Blattgrün, 85 % deckend (gilt auch für das Bild)
hintergrund = "#13221AD9"

# Zeit, volle Zyklus-Punkte, Symbole
vordergrund = "#EAF5E4"

# leere Zyklus-Punkte, Spur des Balkens
gedaempft = "#3F5A47"

# Hintergrundbild (JPG oder PNG) neben dieser Datei: Ranken mit Blättern
bild = "tomate.png"

# Ein Zeichen im Tray statt des Kreises, einfarbig in der Akzentfarbe
tray_zeichen = "🍅"
```

Die Werte oben sind die von *Tomate*; in deiner Datei stehen die Änderungen aus Teil 1.

1. `kurze_pause` auf `"#5BC0D4"` ändern und speichern. Innerhalb von etwa einer Sekunde nutzt das Overlay in kurzen Pausen die neue Farbe.
2. Die Deckkraft ändern: `hintergrund = "#13221A99"` sind 60 %.
3. Die Zeile `bild = …` löschen. Das Overlay zeigt die reine Hintergrundfarbe.

Theme-Editor und Texteditor arbeiten auf derselben Datei. Der Theme-Editor lässt beim Speichern die Kommentare stehen. Speicherst du im Texteditor, während das Einstellungsfenster offen ist, gewinnt die Datei.

Hat die Datei einen Syntaxfehler, ist das Theme im Menü mit der Zeilennummer ausgegraut, z. B. `meine-tomate (Fehler in Zeile 4)`, und das Overlay nutzt *Dunkel*, bis der Fehler behoben ist. Ungültige Werte markiert der Theme-Editor mit ⚠. Alle Felder stehen in der [Theme-Referenz](../reference/).
