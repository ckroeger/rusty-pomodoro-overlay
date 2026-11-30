---
title: Installation
description: Rusty Pomodoro Overlay mit dem Installer, als portable Exe oder aus dem Quelltext installieren.
---

Alle Dateien hängen am [neuesten Release](https://github.com/ckroeger/rusty-pomodoro-overlay/releases/latest). Es gibt drei Wege, der erste wird empfohlen.

## Installer (empfohlen)

`rusty-pomodoro-overlay-setup.exe` herunterladen und ausführen.

- Er braucht **keine Adminrechte** und installiert nach `%LOCALAPPDATA%\Programs\Rusty Pomodoro Overlay\`.
- Er legt einen Eintrag im Startmenü an. Das Kästchen *Mit Windows starten* ist zunächst aus.
- Ein Update ist dasselbe Setup in neuerer Version. Es installiert in denselben Ordner und merkt sich die Wahl bei *Mit Windows starten*.
- Läuft die App, bittet das Setup, sie zu beenden: im Menü des Tray-Icons auf *Beenden* klicken und dann OK wählen.

## Portable Exe

`rusty-pomodoro-overlay.exe` herunterladen und von einem beliebigen Ordner aus starten. Installiert wird nichts, Einstellungen und Themes landen trotzdem im Datenordner (siehe [Einstellungen](../settings/#die-einstellungsdatei)).

## Aus dem Quelltext

Braucht Rust und das Windows SDK, siehe *Bauen* im [README](https://github.com/ckroeger/rusty-pomodoro-overlay#readme). `cargo install --path .` legt die App unter `%USERPROFILE%\.cargo\bin\rusty-pomodoro-overlay.exe` ab.

## SmartScreen-Warnung

**Nichts ist signiert.** Beim ersten Start des Setups oder der Exe warnt Windows SmartScreen vor einem unbekannten Herausgeber. Auf **Weitere Informationen** klicken, dann auf **Trotzdem ausführen**.

Ob ein Download unverändert ist, zeigt der Vergleich mit `SHA256SUMS.txt` vom selben Release:

```powershell
Get-FileHash .\rusty-pomodoro-overlay-setup.exe   # Hash muss in SHA256SUMS.txt stehen (dort klein geschrieben)
```

Hält ein Virenscanner die Datei nach dem Download oder beim Update kurz fest, meldet Windows, sie werde „von einem anderen Prozess verwendet“. Dann ein paar Sekunden warten und erneut versuchen.

## Starten

Gestartet wird über das Startmenü, die Exe direkt oder *Mit Windows starten*. Ein zweiter Start öffnet keine zweite Instanz: Er holt das laufende Overlay nach vorn und lässt es einmal aufblinken.

## Deinstallieren

Über *Einstellungen → Apps → Installierte Apps* in Windows. Das entfernt Programmordner, Startmenü-Eintrag, *Mit Windows starten* und die Grafikwahl der installierten Exe.

Der Datenordner `%USERPROFILE%\.rusty_pomodoro_overlay\` mit Einstellungen und Themes **bleibt** stehen. Wer ihn nicht mehr braucht, löscht ihn von Hand.

## iGPU bevorzugen

Auf Laptops mit zwei Grafikkarten (z. B. Intel + NVIDIA) muss die App auf der **integrierten Grafik** laufen. Auf der dedizierten Grafikkarte ist der Hintergrund des Overlays **nicht durchsichtig**, sondern deckend: Der Alphakanal geht dort verloren, eine Grenze von OpenGL auf solchen Laptops. Nebenbei braucht die App auf der integrierten Grafik deutlich weniger Arbeitsspeicher (gemessen etwa 94 MB statt 168 MB).

Das erledigt die App selbst: Kennt Windows für den Pfad der Exe noch keine Wahl, trägt sie beim Start *Energiesparmodus* ein, denselben Wert wie in den Grafikeinstellungen von Windows. Eine dort schon getroffene Wahl bleibt unangetastet. Der Eintrag hängt am Pfad der Exe, installierte Exe, portable Exe und `cargo run` bekommen also je einen eigenen.

Ändern lässt sich die Wahl so:

1. Windows-Einstellungen → System → Anzeige → Grafik
2. die Exe auswählen, nach dem Installer `%LOCALAPPDATA%\Programs\Rusty Pomodoro Overlay\rusty-pomodoro-overlay.exe`, aus dem Quelltext `%USERPROFILE%\.cargo\bin\rusty-pomodoro-overlay.exe`
3. *Energiesparmodus* oder *Hohe Leistung* wählen

Welche Grafikkarte läuft, zeigt die Zeile *Grafik* im [Einstellungsfenster](../settings/).

## Autostart

*Mit Windows starten* im Einstellungsfenster trägt den Pfad der **gerade laufenden** Exe ein. Also in der installierten Version einschalten, nicht aus `cargo run` heraus, sonst zeigt der Eintrag auf `target\…`. Einen veralteten Pfad korrigiert die App nicht selbst. Der Installer kann denselben Eintrag setzen, das Deinstallieren entfernt ihn immer.
