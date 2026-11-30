---
title: Settings
description: The settings window and the settings file of Rusty Pomodoro Overlay, with every key.
---

## The settings window

*Einstellungen …* (Settings …) in the menu opens the settings window. Every change applies and is saved **at once**; there is no OK button. Close it with ✕ or `Esc`.

![The settings window with the theme Tomate](../../assets/screenshots/einstellungen.png)

- *Ablauf* (Sequence): durations of *Fokusphase* (focus phase), *Kurze Pause* (short break) and *Lange Pause* (long break), *Fokusphasen pro Zyklus* (focus phases per cycle), *Pause automatisch starten* and *Fokus automatisch starten* (start breaks / focus automatically).
- *Hinweis* (Notice): *Ton* (sound), *Signal im Overlay* (flash the overlay), *Overlay bei Phasenwechsel einblenden* (show a hidden overlay on phase change).
- *Aussehen* (Appearance): the theme and the [theme editor](../themes/tutorial/).
- *System*: *Mit Windows starten* (start with Windows), see [Autostart](../installation/#autostart).
- *Datei öffnen* (open file) opens the settings file, *Theme-Ordner öffnen* (open theme folder) the theme folder.
- The bottom line shows the GPU in use (*Grafik*), the version and a link to this site (*Projektseite*).

## The settings file

All settings live in one file:

```
%USERPROFILE%\.rusty_pomodoro_overlay\einstellungen.toml
```

- The app creates it with comments on the first start. The settings window, the menu and the mouse change the same file and keep your comments.
- Edits in a text editor take effect within about a second.
- An invalid value is replaced by its default and reported at the top of the menu, for example `⚠ Einstellungen: fokus_minuten = 500 ungültig, 25 verwendet`. An unknown key is ignored and reported too. A missing key uses its default.
- To start over, delete the file. The app writes a fresh one.
- Changed durations apply from the next phase of that type; a phase that is *bereit* (ready) takes them at once. A changed number of focus phases applies from the next cycle.

The same folder holds the theme folder `themes\` and, after a crash, `absturz.txt`.

## Reference

| Key | Type | Default | Meaning |
|---|---|---|---|
| `fokus_minuten` | whole number 1–180 | `25` | length of a focus phase in minutes |
| `kurze_pause_minuten` | whole number 1–180 | `5` | length of a short break in minutes |
| `lange_pause_minuten` | whole number 1–180 | `15` | length of the long break in minutes |
| `fokusphasen_pro_zyklus` | whole number 1–12 | `4` | focus phases per cycle; the long break follows the last one |
| `pause_automatisch_starten` | `true` / `false` | `true` | start a break by itself when a focus phase runs out |
| `fokus_automatisch_starten` | `true` / `false` | `false` | start a focus phase by itself when a break runs out |
| `ton` | `true` / `false` | `true` | play a sound when a phase runs out |
| `signal_im_overlay` | `true` / `false` | `true` | flash the overlay when a phase runs out |
| `overlay_bei_phasenwechsel_einblenden` | `true` / `false` | `false` | show a hidden overlay when a phase runs out |
| `theme` | text | `"dunkel"` | active theme: `"dunkel"`, `"hell"` or the file name of a theme without `.toml` |
| `immer_im_vordergrund` | `true` / `false` | `true` | keep the overlay above other windows |
| `overlay_anzeigen` | `true` / `false` | `true` | show the overlay; hidden, the timer keeps running |
| `skalierung` | whole number 50–300 | `100` | size of the overlay in percent |
| `position` | two whole numbers | missing | top left corner in screen pixels, e.g. `[1600, 900]`; missing means bottom right |

*Click-through* and *Mit Windows starten* are not in the file: click-through is always off after a start, and starting with Windows is an entry in the Windows registry.
