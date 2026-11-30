---
title: Theme reference
description: Every field of a theme file, the built-in themes, background images and tray characters.
---

## Theme files

Your own themes are TOML files in the theme folder:

```
%USERPROFILE%\.rusty_pomodoro_overlay\themes\
```

- Each `*.toml` file is one theme. Its file name without `.toml` is the theme's key, which the setting `theme` stores (`tomate` for `tomate.toml`).
- The keys `dunkel` and `hell` are reserved for the built-in themes. A file with one of these names is greyed out in the menu with `(Name reserviert)` (name reserved).
- A **missing** field takes its value from *Dunkel* (dark). An **invalid** or **unknown** field is ignored; then the value from *Dunkel* applies too. The theme editor marks invalid values with ⚠.
- The app checks the folder every second. Changes in a text editor show within about a second.
- A file with a syntax error is greyed out in the menu with its line number, e.g. `tomate (Fehler in Zeile 4)`. If it is the active theme, *Dunkel* applies until the file is fixed.

## Fields

| Field | Type | Meaning |
|---|---|---|
| `name` | text, optional | name in the menu; missing means the file name without `.toml` |
| `schrift` | `"ubuntu"`, `"inter"` or `"jetbrains_mono"` | font for the time and the phase word |
| `fokus` | colour | accent colour of a focus phase |
| `kurze_pause` | colour | accent colour of a short break |
| `lange_pause` | colour | accent colour of the long break |
| `hintergrund` | colour with opacity | surface of the overlay |
| `vordergrund` | colour | time, full cycle dots, symbols |
| `gedaempft` | colour | empty cycle dots, track of the progress bar |
| `bild` | path, optional | background image, JPG or PNG, relative to the theme file |
| `tray_zeichen` | text, optional | one character in the tray instead of the dot |

- **Colours** are written `"#RRGGBB"` or `"#RRGGBBAA"`. Only `hintergrund` uses the alpha channel `AA`: it is the opacity of the overlay, e.g. `"#1E1E1ED9"` = 85 %. The other colours are always solid; an alpha channel there is ignored.
- The **accent colour** of the current phase colours the phase word, the fill of the progress bar, the ring around the current cycle dot, the flash when a phase runs out and the tray icon.
- **Dimmed** (paused or ready) means: the colour is mixed 50 % with the background colour. This is the same for all themes.
- Layout and size are not part of a theme. The font can only be one of the three built in.

## Built-in themes

*Dunkel* (dark) and *Hell* (light) are built in, cannot be changed, have no image and use the dot in the tray. *Dunkel* is the default. The app does not follow the light or dark mode of Windows.

| Field | Dunkel | Hell |
|---|---|---|
| `hintergrund` | `#1E1E1ED9` (85 %) | `#F5F5F5E6` (90 %) |
| `vordergrund` | `#F0F0F0` | `#202020` |
| `gedaempft` | `#5A5A5A` | `#B0B0B0` |
| `fokus` | `#E5534B` | `#C62828` |
| `kurze_pause` | `#4CAF50` | `#2E7D32` |
| `lange_pause` | `#42A5F5` | `#1565C0` |
| `schrift` | `ubuntu` | `ubuntu` |

To change one, copy it in the theme editor, see the [tutorial](../tutorial/).

The example theme *Tomate* is an ordinary theme file; the [tutorial](../tutorial/#part-2-the-same-theme-as-a-file) shows it in full.

## Background image

- The image **replaces** the background colour. The opacity of `hintergrund` applies to the image; with a PNG it is multiplied with the image's own alpha channel.
- It **fills** the overlay: scaled proportionally until the whole surface is covered and cropped in the middle. It is never distorted.
- Large images are scaled down when loaded. Until the image is ready, the background colour shows.
- If the image is missing or cannot be read, the theme stays usable with the background colour, and the menu shows e.g. `Tomate (Bild fehlt)` (image missing).
- *Bild wählen …* in the theme editor copies the image into the theme folder. If a different file with the same name is already there, it counts up: `foto.jpg` → `foto-2.jpg`.

## Tray character

- Without `tray_zeichen` the tray icon is a filled dot in the accent colour.
- With `tray_zeichen` it shows that character, drawn in **one colour**, the accent colour. Coloured emoji lose their colours, only the outline remains. The outline comes from the Windows fonts *Segoe UI Symbol* or *Segoe UI Emoji*.
- It must be **one** Unicode character. A variation selector at the end (U+FE0E, U+FE0F) is ignored. Sequences of several characters cannot be drawn: skin tones (👍🏽), joined emoji (👨‍💻), flags and keycaps. Then, and for an empty field or a character neither font knows, the dot is used. The theme editor shows *⚠ nicht darstellbar, Kreis wird verwendet* (cannot be drawn, dot used instead).
- While paused or ready the icon is dimmed, like the overlay.
