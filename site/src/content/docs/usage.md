---
title: Usage
description: How to use the overlay, the tray icon and the menu of Rusty Pomodoro Overlay.
---

## Phases and cycle

A cycle has four *Fokusphasen* (focus phases) of 25 minutes by default. After each one comes a short break of 5 minutes, after the last one a long break of 15 minutes. Then the next cycle begins. Durations and the number of focus phases per cycle are [settings](../settings/).

Each phase is in one of three states:

- *läuft* (running): the time counts down.
- *angehalten* (paused): the time stands still.
- *bereit* (ready): the phase has not started yet. If the previous phase ran out, the overlay shows the **overtime** as `+MM:SS` until you start.

When a phase runs out, the next one starts by itself or waits as *bereit*, depending on *Pause automatisch starten* (start breaks automatically, on by default) and *Fokus automatisch starten* (start focus automatically, off by default).

The timer is not saved. After a restart the app begins with focus phase 1.

## The overlay

From top to bottom the overlay shows the time, the phase word (*Fokus*, *Pause*, *Lange Pause* – focus, break, long break), one dot per focus phase of the cycle and a progress bar. Paused or ready phases are dimmed.

| Action | Effect |
|---|---|
| **Left click** | start, pause, resume |
| **Space** | the same, while the overlay has the focus (click it once) |
| **Drag** | move the overlay; it slides back if it ends up partly off screen |
| **`Ctrl` + mouse wheel** | resize from 50 % to 300 % in 10 % steps |
| **Right click**, `Shift+F10` or the menu key | open the menu |

Position and size are kept across restarts. **Alt+F4** on the overlay does nothing on purpose: quit with *Beenden* (Quit) in the menu.

## The tray icon

The tray icon is a dot (or the theme's [tray character](../themes/reference/#tray-character)) in the colour of the current phase, dimmed while paused or ready. Its tooltip shows the state, for example `Fokus 3/4 · läuft · 12:34`. Left and right click open the menu.

## The menu

![The open tray menu](../../assets/screenshots/menue.png)

The tray icon and a right click on the overlay open the same menu:

| Entry | Meaning |
|---|---|
| *Starten* / *Anhalten* / *Fortsetzen* | start / pause / resume |
| *Überspringen* | skip: go to the next phase; a skipped focus phase counts as done |
| *Phase zurücksetzen* | reset phase: the same phase again from the start, progress in the cycle stays |
| *Neu beginnen* | start over: new cycle with focus phase 1 |
| *Immer im Vordergrund* | always on top |
| *Click-through* | clicks go through the overlay; switch it off again via the tray icon |
| *Overlay anzeigen* | show the overlay; hidden, the timer keeps running |
| *Ton* | sound when a phase runs out |
| *Theme ▸* | choose a theme, open the theme folder |
| *Einstellungen …* | settings window |
| *Beenden* | quit |

Entries that would change nothing are greyed out. Nothing asks for confirmation. If the settings file has an error, a line with ⚠ appears at the top; a click on it opens the file.

## When a phase runs out

- A **sound**: one for the end of a focus phase, one for the end of a break. No sound while a full-screen app or a presentation is running.
- The overlay **flashes** three times in the colour of the new phase (*Signal im Overlay*, signal in the overlay).
- If *Overlay bei Phasenwechsel einblenden* (show overlay on phase change) is on, a hidden overlay appears again.

Skipping, starting or resetting gives no signal.

## Limits

- On the dedicated GPU of a laptop with two graphics cards the background is solid; see [Prefer the integrated GPU](../installation/#prefer-the-integrated-gpu).
- Windows 11 *Do not disturb* is not detected. Only full-screen apps and presentations mute the sound.
- The timer state is not saved.
