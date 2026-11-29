---
title: Theme-Werte per Schieberegler
labels: [wayfinder:grilling]
status: closed
assignee: ckr
blocked_by: []
---

# Theme-Werte per Schieberegler

## Question

Wie genau stellt man in v1.1.0 Theme-Werte per Schieberegler im Einstellungsfenster ein? Welche Werte bekommen einen Regler (nur die Deckkraft von `hintergrund` oder auch Farben)? Was passiert bei den eingebauten Themes *Dunkel*/*Hell*, die nicht änderbar sind (SPEC 7.2): Regler ausgegraut, beim Ziehen eine Kopie als eigenes Theme anlegen, oder ein Wert in der Einstellungsdatei, der das Theme überlagert? Wie wird in die Theme-Datei geschrieben (mit `toml_edit` wie die Einstellungsdatei: Kommentare bleiben, atomar, verzögert beim Ziehen)? Wird zusätzlich die einheitliche Deckkraft des ganzen Fensters (`LWA_ALPHA` aus dem Spike, auch die Ziffern werden durchsichtig) gebraucht? Ergebnis: Verhalten, das in SPEC übernommen werden kann.

## Kontext

- Offene Fragen und Anlass in [docs/nach-v1.md](../../../nach-v1.md), Abschnitt „Theme-Werte per Schieberegler einstellen“.
- Theming in [SPEC.md](../../../../SPEC.md) Abschnitt 7, Einstellungsfenster und Schreiben der Einstellungsdatei ebenda.
- Aus der ersten Karte: [Theming](../../pomodoro-overlay-spec/tickets/07-theming.md) und [Einstellungen und Speichern](../../pomodoro-overlay-spec/tickets/08-einstellungen.md). Die einheitliche Deckkraft geht laut [Overlay-Spike](../../pomodoro-overlay-spec/tickets/02-overlay-spike.md) als einzige auch auf der dGPU von Hybrid-Laptops.

## Resolution

**Das Einstellungsfenster bekommt im Abschnitt *Aussehen* einen vollständigen Theme-Editor** (Name, Schrift, sechs Farben, Deckkraft, Bild, Tray-Zeichen). Im Grilling am 2026-11-29 entschieden:

1. **Umfang:** alle Theme-Felder, nicht nur die Deckkraft.
2. **Eingebaute Themes** (*Dunkel*, *Hell*) bleiben unveränderlich: Im Editor ist alles unterhalb der Theme-Auswahl ausgegraut, Hinweis „Eingebautes Theme – nicht änderbar“. Die Schaltfläche **Als eigenes Theme kopieren** gibt es für jedes Theme. Keine Kopie bei der ersten Änderung, keine Überlagerung in der Einstellungsdatei.
3. **Kopieren:** Eine Zeile `Name [ <Name> Kopie ] [Anlegen] [Abbrechen]` erscheint. Der Schlüssel wird aus dem Namen abgeleitet: Kleinbuchstaben, `ä→ae`, `ö→oe`, `ü→ue`, `ß→ss`, alles außer `a–z0–9` → `-`, mehrere `-` zu einem, `-` am Rand weg, leer → `theme`. *Anlegen* ist gesperrt bei leerem Namen oder wenn der Name (ohne Beachtung der Groß-/Kleinschreibung) oder der Schlüssel schon vergeben ist (auch `dunkel`/`hell`), mit dem Hinweis „Name schon vergeben“. Anlegen erstellt bei Bedarf den Theme-Ordner, schreibt die Datei, aktiviert das Theme und gibt den Editor frei.
4. **Inhalt der Kopie:** Bei eingebauten Themes eine vollständige Datei mit allen Feldern und kurzen Kommentaren (`bild`, `tray_zeichen` auskommentiert). Bei eigenen Themes wird der Dateitext unverändert übernommen, nur `name` wird ersetzt oder ergänzt (`toml_edit`). Das Bild wird nicht kopiert, der relative Pfad gilt weiter.
5. **Schreiben:** mit `toml_edit` (Kommentare und Reihenfolge bleiben, vorher frisch einlesen), atomar über `<schlüssel>.toml.tmp`. Jede Änderung wirkt sofort im Speicher. Geschrieben wird für **alle** Theme-Felder erst nach **1 s ohne weitere Änderung**, sofort beim Schließen des Fensters und vor einem Theme-Wechsel. Eigene Schreibvorgänge lösen kein erneutes Einlesen aus. In eine kaputte Datei wird nie geschrieben: Ein kaputtes aktives Theme fällt auf *Dunkel* zurück, der Editor ist dann gesperrt. Schreib- und Kopierfehler erscheinen als ⚠-Zeile in *Aussehen*, der Wert gilt bis dahin nur im Speicher.
6. **Anzeige:** immer der wirksame Wert. Geerbte Werte werden nicht gekennzeichnet, es gibt kein „zurück auf erben“. Ungültige Werte in der Datei bekommen ⚠ mit Grund (z. B. `fokus: "#GGG" ist keine Farbe`). Eine Änderung ersetzt den ungültigen Wert.
7. **Bedienelemente:** Farben über den egui-Farbknopf (`color_edit_button_srgb`, deckend) mit dem Hex-Wert als Text daneben. **Deckkraft** als eigener Regler 0–100 % in 1-%-Schritten, er schreibt den Alphakanal von `hintergrund`. Schrift als Auswahlliste „Ubuntu“ / „Inter“ / „JetBrains Mono“. Die Breite des Fensters bleibt fest, die Höhe richtet sich nach dem Inhalt.
8. **Bild:** `[Bild wählen …]  <dateiname>  [✕]`. Der Windows-Dialog „Öffnen“ (`GetOpenFileNameW`, `windows-sys`-Feature `Win32_UI_Controls_Dialogs`) mit dem Filter JPG/PNG. Das Bild wird in den Theme-Ordner kopiert (nicht, wenn es schon dort liegt). Bei gleichem Namen und anderem Inhalt wird hochgezählt (`foto-2.jpg`). `bild` wird relativ eingetragen. ✕ entfernt nur das Feld, die Datei bleibt. Bei fehlendem oder kaputtem Bild steht dort `(Bild fehlt)`. Während der Dialog offen ist, steht die Event-Loop (wie beim Tray-Menü).
9. **Tray-Zeichen:** ein kurzes Textfeld, es gilt die 1-s-Regel. Ist das Zeichen nicht darstellbar, steht daneben ⚠ „nicht darstellbar, Kreis wird verwendet“. Gespeichert wird trotzdem. Ein leeres Feld oder ✕ entfernt das Feld. Keine Vorschau, keine Zeichenauswahl. Prüfliste: Die Emoji-Leiste (Win + .) funktioniert im Feld.
10. **Name ändern:** Der Dateiname bzw. Schlüssel bleibt. Ist der Name leer oder vergeben, steht darunter ⚠, und der Wert wird weder angewendet noch gespeichert. Beim Schließen wird er verworfen.
11. **Keine einheitliche Deckkraft** (`LWA_ALPHA`) in diesem Schritt. Falls später nötig, kommt sie als Einstellung (nicht als Theme-Feld) dazu.
12. **Kein Löschen** im Fenster. Gelöscht wird im Explorer, die vorhandene Rückfall-Regel (SPEC 7.4) gilt.

Glossar: keine neuen Begriffe. Folge-Ticket: [Beispiel-Theme](07-beispiel-theme.md).
