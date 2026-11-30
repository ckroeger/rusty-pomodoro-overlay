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

## Bewusst offen gelassen

- **Signieren** der Exe und des Installers (Artifact Signing nur USA/Kanada für Einzelpersonen); kostenlos ohne Warnung ginge nur der Microsoft Store mit MSIX, der den `Run`-Autostart bricht.
- `cargo auditable`, SBOM als SPDX.
- **Englische App** (Menü, Einstellungsfenster): ein eigenes Vorhaben; die Projektseite erklärt die deutschen Begriffe auf Englisch.
