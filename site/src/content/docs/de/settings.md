---
title: Einstellungen
description: Einstellungsfenster und Einstellungsdatei von Rusty Pomodoro Overlay, mit allen Schlüsseln.
---

## Das Einstellungsfenster

*Einstellungen …* im Menü öffnet das Einstellungsfenster. Jede Änderung gilt und speichert **sofort**, einen OK-Knopf gibt es nicht. Geschlossen wird es mit ✕ oder `Esc`.

![Das Einstellungsfenster mit dem Theme Tomate](../../../assets/screenshots/einstellungen.png)

- *Ablauf*: Dauer von *Fokusphase*, *Kurze Pause* und *Lange Pause*, *Fokusphasen pro Zyklus*, *Pause automatisch starten* und *Fokus automatisch starten*.
- *Hinweis*: *Ton*, *Signal im Overlay*, *Overlay bei Phasenwechsel einblenden*.
- *Aussehen*: das Theme und der [Theme-Editor](../themes/tutorial/).
- *System*: *Mit Windows starten*, siehe [Autostart](../installation/#autostart).
- *Datei öffnen* öffnet die Einstellungsdatei, *Theme-Ordner öffnen* den Theme-Ordner.
- Die letzte Zeile zeigt die verwendete Grafikkarte (*Grafik*), die Version und einen Link auf diese Seite (*Projektseite*).

## Die Einstellungsdatei

Alle Einstellungen stehen in einer Datei:

```
%USERPROFILE%\.rusty_pomodoro_overlay\einstellungen.toml
```

- Die App legt sie beim ersten Start mit Kommentaren an. Einstellungsfenster, Menü und Maus ändern dieselbe Datei und lassen die Kommentare stehen.
- Änderungen im Texteditor wirken innerhalb von etwa einer Sekunde.
- Einen ungültigen Wert ersetzt die App durch die Voreinstellung und meldet ihn oben im Menü, z. B. `⚠ Einstellungen: fokus_minuten = 500 ungültig, 25 verwendet`. Ein unbekannter Schlüssel wird ignoriert und ebenfalls gemeldet. Ein fehlender Schlüssel bekommt die Voreinstellung.
- Wer neu anfangen will, löscht die Datei. Die App schreibt eine frische.
- Eine geänderte Dauer gilt ab der nächsten Phase dieses Typs; eine Phase in *bereit* übernimmt sie sofort. Geänderte Fokusphasen pro Zyklus gelten ab dem nächsten Zyklus.

Im selben Ordner liegen der Theme-Ordner `themes\` und nach einem Absturz `absturz.txt`.

## Referenz

| Schlüssel | Typ | Voreinstellung | Bedeutung |
|---|---|---|---|
| `fokus_minuten` | ganze Zahl 1–180 | `25` | Dauer einer Fokusphase in Minuten |
| `kurze_pause_minuten` | ganze Zahl 1–180 | `5` | Dauer einer kurzen Pause in Minuten |
| `lange_pause_minuten` | ganze Zahl 1–180 | `15` | Dauer der langen Pause in Minuten |
| `fokusphasen_pro_zyklus` | ganze Zahl 1–12 | `4` | Fokusphasen pro Zyklus; nach der letzten kommt die lange Pause |
| `pause_automatisch_starten` | `true` / `false` | `true` | Pause startet von selbst, wenn eine Fokusphase abläuft |
| `fokus_automatisch_starten` | `true` / `false` | `false` | Fokusphase startet von selbst, wenn eine Pause abläuft |
| `ton` | `true` / `false` | `true` | Ton, wenn eine Phase abläuft |
| `signal_im_overlay` | `true` / `false` | `true` | Overlay blinkt, wenn eine Phase abläuft |
| `overlay_bei_phasenwechsel_einblenden` | `true` / `false` | `false` | ausgeblendetes Overlay erscheint, wenn eine Phase abläuft |
| `theme` | Text | `"dunkel"` | aktives Theme: `"dunkel"`, `"hell"` oder der Dateiname eines Themes ohne `.toml` |
| `immer_im_vordergrund` | `true` / `false` | `true` | Overlay über allen anderen Fenstern |
| `overlay_anzeigen` | `true` / `false` | `true` | Overlay sichtbar; ausgeblendet läuft der Timer weiter |
| `skalierung` | ganze Zahl 50–300 | `100` | Größe des Overlays in Prozent |
| `position` | zwei ganze Zahlen | fehlt | obere linke Ecke in Bildschirmpixeln, z. B. `[1600, 900]`; fehlt der Wert, unten rechts |

*Click-through* und *Mit Windows starten* stehen nicht in der Datei: Click-through ist nach dem Start immer aus, *Mit Windows starten* ist ein Eintrag in der Registry von Windows.
