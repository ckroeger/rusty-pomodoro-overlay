# Nach v1

Wünsche und Folgeschritte, die bewusst nicht mehr in v1 kommen. Vor der Umsetzung jeweils Details klären und die SPEC erweitern.

## Theme-Werte per Schieberegler einstellen

Gewünscht beim Durchgehen der Prüfliste (2026-11-28): Schieberegler wie im Overlay-Spike, z. B. für die Deckkraft des Hintergrunds, im Einstellungsfenster. Der Wert wird ins Theme übernommen.

Offene Fragen:
- Welche Werte genau: nur die Deckkraft von `hintergrund` oder auch Farben?
- Eingebaute Themes sind nicht änderbar (SPEC 7.2). Was passiert bei *Dunkel*/*Hell*: ausgegraut, eine Kopie als eigenes Theme anlegen, oder ein Wert in der Einstellungsdatei, der das Theme überlagert?
- Schreiben in eine Theme-Datei mit `toml_edit` wie bei der Einstellungsdatei (Kommentare bleiben, atomar, verzögert beim Ziehen des Reglers).
- Die einheitliche Deckkraft aus dem Spike (`LWA_ALPHA`, auch die Ziffern werden durchsichtig) ist etwas anderes als die Deckkraft des Hintergrunds. Wird sie auch gebraucht? Sie ginge als einzige auch auf der dGPU von Hybrid-Laptops.

## tray-icon 0.27 / muda 0.22

Siehe SPEC 2.2: v1 bleibt bei 0.26/0.21, das Update ist ein eigener Schritt.
