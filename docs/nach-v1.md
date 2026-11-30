# Nach v1

Wünsche, die in keiner ausgearbeiteten Version stecken. v1.1.0 bis v1.5.0 stehen fertig in der [SPEC](../SPEC.md) (Liste *Versionen* oben), entschieden in der Karte [Features nach v1](wayfinder/features-nach-v1/map.md). Vor der Umsetzung eines Punkts hier jeweils Details klären und die SPEC erweitern.

## Weitere Beispiel-Themes

Offen als optionale Tickets der Karte, ein Ja wird nachträglich in SPEC 7.3 eingearbeitet:
- [Beispiel-Theme Terminal](wayfinder/features-nach-v1/tickets/10-beispiel-theme-terminal.md)
- [Beispiel-Theme Natur](wayfinder/features-nach-v1/tickets/11-beispiel-theme-natur.md)
- [Pip-Boy-Theme](wayfinder/features-nach-v1/tickets/13-pipboy-theme.md)

## Später gewünscht

- **winget:** kann mit `InstallerType: inno` auf denselben Installer zeigen (SPEC 14.4).
- **Frei gestaltbare Overlay-Layouts** und **Klänge je Theme.**
- **Einheitliche Deckkraft des ganzen Fensters** (`LWA_ALPHA`): nur falls auf einem Laptop mit dGPU nötig, dann als Einstellung, nicht als Theme-Feld.

## Screenshots der Projektseite neu aufnehmen

Die Bilder für v1.5.0 (`site/src/assets/screenshots/`) weichen von SPEC 14.5 und dem Text der Anleitung ab; so übernommen am 2026-11-30, später neu aufnehmen. Am besten mit frischem Theme-Ordner (nur *Dunkel*, *Hell*, *Tomate*), der Exe ab v1.5.0 und der Anleitung wörtlich nachgemacht:
- `overlay-tomate.png`: zeigt *Dunkel* statt *Tomate*, nur 150 × 83 px (Startseite; größer aufnehmen, 200–300 %).
- `einstellungen.png`: *Dunkel* statt *Tomate*, Version 1.3.1 ohne die Links „Anleitung …“ und „Projektseite“.
- `tutorial-kopieren.png`, `tutorial-farben.png`, `tutorial-deckkraft.png`: Prototyp-Theme *Tomate A (Sauce)* statt *Tomate* → „Meine Tomate“; bei der Deckkraft fehlt das Overlay daneben.
- `tutorial-bild.png`: zeigt den offenen Dialog *Bild wählen* (mit persönlichen Ordner- und Dateinamen) statt Feld *Bild* mit gewähltem Bild und Overlay.
- `tutorial-ergebnis.png`: Menü *Theme ▸* mit Test-Themes statt Overlay mit *Meine Tomate*.

Passen: `menue.png`, `tutorial-schrift.png`, `tutorial-tray.png`.

## Bewusst offen gelassen

- **Signieren** der Exe und des Installers (Artifact Signing nur USA/Kanada für Einzelpersonen); kostenlos ohne Warnung ginge nur der Microsoft Store mit MSIX, der den `Run`-Autostart bricht.
- `cargo auditable`, SBOM als SPDX.
- **Englische App** (Menü, Einstellungsfenster): ein eigenes Vorhaben; die Projektseite erklärt die deutschen Begriffe auf Englisch.
