---
title: Installation
description: Install Rusty Pomodoro Overlay with the installer, as a portable exe or from source.
---

All files are attached to the [latest release](https://github.com/ckroeger/rusty-pomodoro-overlay/releases/latest). There are three ways, the first is recommended.

## Installer (recommended)

Download and run `rusty-pomodoro-overlay-setup.exe`.

- It needs **no admin rights** and installs to `%LOCALAPPDATA%\Programs\Rusty Pomodoro Overlay\`.
- It adds one entry to the Start menu. The option *Mit Windows starten* (Start with Windows) is off by default.
- An update is the same setup in a newer version. It installs into the same folder and remembers your choice for starting with Windows.
- If the app is running, the setup asks you to quit it first: click *Beenden* (Quit) in the tray icon menu, then choose OK.

## Portable exe

Download `rusty-pomodoro-overlay.exe` and start it from any folder. Nothing is installed, but settings and themes still go to the data folder (see [Settings](../settings/#the-settings-file)).

## From source

Needs Rust and the Windows SDK; see *Bauen* (Build) in the [README](https://github.com/ckroeger/rusty-pomodoro-overlay#readme). `cargo install --path .` puts the app at `%USERPROFILE%\.cargo\bin\rusty-pomodoro-overlay.exe`.

## SmartScreen warning

**Nothing is signed.** The first time you start the setup or the exe, Windows SmartScreen warns about an unknown publisher. Click **More info**, then **Run anyway** (on a German Windows: „Weitere Informationen“ → „Trotzdem ausführen“).

To check that a download is unchanged, compare its hash with `SHA256SUMS.txt` from the same release:

```powershell
Get-FileHash .\rusty-pomodoro-overlay-setup.exe   # the hash must be in SHA256SUMS.txt (lower case there)
```

If a virus scanner holds the file for a moment after the download or during an update, Windows reports that it is “being used by another process”. Wait a few seconds and try again.

## Starting

Start the app from the Start menu, the exe or with *Mit Windows starten*. A second start does not open a second instance: it brings the running overlay to the front and lets it flash once.

## Uninstalling

Use *Settings → Apps → Installed apps* in Windows. This removes the program folder, the Start menu entry, starting with Windows and the graphics choice for the installed exe.

The data folder `%USERPROFILE%\.rusty_pomodoro_overlay\` with your settings and themes **stays**. Delete it by hand if you no longer need it.

## Prefer the integrated GPU

On laptops with two graphics cards (for example Intel + NVIDIA) the app must run on the **integrated GPU**. On the dedicated GPU the overlay background is **not see-through** but solid: the alpha channel gets lost there, a limit of OpenGL on such laptops. On the integrated GPU the app also needs much less memory (measured about 94 MB instead of 168 MB).

The app takes care of this itself: if Windows has no choice yet for the path of the exe, it sets *Power saving* at start, the same value as in Windows' graphics settings. A choice you made there stays untouched. The entry belongs to the path of the exe, so the installed exe, a portable exe and `cargo run` each get their own.

To change the choice:

1. Windows Settings → System → Display → Graphics
2. select the exe: after the installer `%LOCALAPPDATA%\Programs\Rusty Pomodoro Overlay\rusty-pomodoro-overlay.exe`, from source `%USERPROFILE%\.cargo\bin\rusty-pomodoro-overlay.exe`
3. choose *Power saving* or *High performance*

The line *Grafik* (Graphics) in the [settings window](../settings/) shows which GPU is in use.

## Autostart

*Mit Windows starten* (Start with Windows) in the settings window registers the path of the exe that is **running right now**. So switch it on in the installed version, not from `cargo run`, or the entry points to `target\…`. The app does not fix an outdated path by itself. The installer can set the same entry, and uninstalling always removes it.
