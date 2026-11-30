---
title: Create a theme
description: Step by step to your own theme, first in the theme editor, then as a TOML file.
---

In this tutorial you turn the example theme *Tomate* (tomato) into your own theme *Meine Tomate* (my tomato). Part 1 uses the theme editor in the settings window, part 2 the same file in a text editor. Every field is described in the [theme reference](../reference/).

:::note
*Tomate* comes with the app: on the first start it is written to the theme folder `%USERPROFILE%\.rusty_pomodoro_overlay\themes\`. It only appears if that folder did not exist yet. If it is missing, rename or delete the theme folder and restart the app, or follow along with a copy of *Dunkel* (dark).
:::

## Part 1: the theme editor

### Copy Tomate

1. Open the menu (right click on the overlay or click the tray icon) and choose *Einstellungen …* (Settings …).
2. Under *Aussehen* (Appearance), choose *Tomate* from the list next to *Theme*.
3. Click *Als eigenes Theme kopieren* (copy as own theme). A line *Name* appears, filled in with “Tomate Kopie”.
4. Type `Meine Tomate` and click *Anlegen* (create).

![The copy line with the name Meine Tomate](../../../assets/screenshots/tutorial-kopieren.png)

The app writes `meine-tomate.toml` to the theme folder and makes it the active theme. The file name comes from the name: lower case, umlauts spelled out, everything else becomes `-`. If the name is already taken, *Anlegen* stays disabled and *⚠ Name schon vergeben* (name already taken) appears.

The built-in themes *Dunkel* and *Hell* (dark, light) cannot be changed: their fields are greyed out under *Eingebautes Theme – nicht änderbar* (built-in theme – cannot be changed). Copying works for every theme.

Every change below shows on the overlay at once. The app saves it to the file about a second after your last change, and when you close the window.

### Accent colours

*Fokus*, *Kurze Pause* and *Lange Pause* (focus, short break, long break) are the accent colours of the three phases. They colour the phase word, the progress bar, the ring around the current dot, the flash and the tray icon.

Click the colour button next to *Fokus* and pick a new colour. The hex value `#RRGGBB` is shown next to the button.

![The open colour picker at Fokus](../../../assets/screenshots/tutorial-farben.png)

*Hintergrund* (background) is the overlay surface, *Vordergrund* (foreground) the time, full dots and symbols, *Gedämpft* (muted) the empty dots and the track of the bar.

### Opacity

*Deckkraft* (opacity) sets how solid the background is, from 0 % (fully see-through) to 100 %. *Tomate* uses 85 %. The digits always stay solid.

![The opacity slider next to the overlay](../../../assets/screenshots/tutorial-deckkraft.png)

:::caution
If the background stays solid at every opacity, the app runs on the dedicated GPU of your laptop. See [Prefer the integrated GPU](../../installation/#prefer-the-integrated-gpu).
:::

### Font

*Schrift* (font) offers *Ubuntu*, *Inter* and *JetBrains Mono* for the time and the phase word. All three have digits of equal width, so the time does not jitter.

![The open font list](../../../assets/screenshots/tutorial-schrift.png)

### Background image

Click *Bild wählen …* (choose image …) next to *Bild* (image) and pick a JPG or PNG. The app copies it to the theme folder and shows its file name. The image fills the overlay and is cropped in the middle. The opacity applies to the image too.

![The field Bild with a chosen image, and the overlay](../../../assets/screenshots/tutorial-bild.png)

✕ removes the image from the theme; the file stays in the theme folder. *Meine Tomate* starts with the vine pattern `tomate.png` of *Tomate*.

### Tray character

*Tray-Zeichen* (tray character) replaces the dot in the tray with a single character, drawn in one colour: the accent colour of the phase. *Tomate* uses 🍅. Try ☕ or ★. The emoji panel of Windows (`Win` + `.`) works in the field.

![The field Tray-Zeichen and the tray icon](../../../assets/screenshots/tutorial-tray.png)

If the character cannot be drawn (for example 👍🏽 or 👨‍💻, which consist of several characters), *⚠ nicht darstellbar, Kreis wird verwendet* (cannot be drawn, dot used instead) appears and the tray shows the dot.

### Done

Your theme is ready and active. It is listed in the menu under *Theme ▸*.

![The overlay with Meine Tomate](../../../assets/screenshots/tutorial-ergebnis.png)

*Name* in the editor renames the theme in the menu; the file name stays the same. To delete a theme, delete its file in Explorer.

## Part 2: the same theme as a file

Every theme is a small TOML file. Click *Theme-Ordner öffnen* (open theme folder) in the settings window or under *Theme ▸* and open `meine-tomate.toml` in a text editor. Because it is a copy of *Tomate*, it still carries all of its comments:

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

The comments are German; in short: colours are `"#RRGGBB"`, only the background takes `"#RRGGBBAA"` where `AA` is the opacity (`D9` = 85 %). A missing field takes its value from *Dunkel*. The values above are those of *Tomate*; yours show the changes from part 1.

1. Change `kurze_pause` to `"#5BC0D4"` and save. Within about a second the overlay uses the new colour during short breaks.
2. Change the opacity: `hintergrund = "#13221A99"` is 60 %.
3. Delete the line `bild = …`. The overlay shows the plain background colour.

The theme editor and the text editor work on the same file. The editor keeps your comments when it saves. If you save in the text editor while the settings window is open, the file wins.

If the file has a syntax error, the theme is greyed out in the menu with the line number, for example `meine-tomate (Fehler in Zeile 4)`, and the overlay falls back to *Dunkel* until you fix it. Invalid values are marked with ⚠ in the theme editor. See the [theme reference](../reference/) for every field.
