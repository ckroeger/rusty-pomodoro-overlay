---
title: Aussehen von Tomate
labels: [wayfinder:prototype]
status: closed
assignee: ckr
blocked_by: [07]
---

# Aussehen von Tomate

## Question

Welche genauen Werte bekommt das Beispiel-Theme *Tomate*: sechs Farben (Fokus tomatenrot, kurze Pause blattgrün, lange Pause, Hintergrund mit Deckkraft, Vordergrund, gedämpft), Schrift, Tray-Zeichen und das Muster-PNG? Zwei bis drei Entwürfe als echte Theme-Dateien mit Muster bauen, in der laufenden v1 ausprobieren (über hellem und dunklem Desktop, gedimmt bei *angehalten*/*bereit*, Tray-Icon in 16–32 px) und einen wählen. Taugt 🍅 aus *Segoe UI Emoji* als einfarbige Kontur, sonst welches Zeichen? Ergebnis: fertige `assets/tomate.toml` (alle Felder, kurz kommentiert) und `assets/tomate.png` (selbst gemacht, unter 20 KB, Lizenz eigen).

## Kontext

- Rahmen aus [Beispiel-Theme](07-beispiel-theme.md): Name, Schlüssel `tomate`, Auslieferung, Größengrenze 7 MB.
- Felder und Bildregeln: [SPEC.md](../../../../SPEC.md) 7.1, 7.5, 7.6.
- Ein Tomaten-Motiv könnte auch für das [App-Icon](08-app-icon.md) dienen.

## Resolution

Entschieden am 2026-11-29 mit dem Prototyp: drei Entwürfe als echte Theme-Dateien in der laufenden v1 ausprobiert, A „Sauce“ (dunkles Rot, Tomatenkerne, Inter), B „Küchentuch“ (Creme, Vichy-Karo, Ubuntu) und **C „Beet“, gewählt und unverändert übernommen**.

- **Werte:** `schrift = "jetbrains_mono"`, `fokus = "#F2553A"` (tomatenrot), `kurze_pause = "#8BD45B"` (blattgrün), `lange_pause = "#E8C547"` (sonnengelb), `hintergrund = "#13221AD9"` (dunkles Blattgrün, 85 %), `vordergrund = "#EAF5E4"`, `gedaempft = "#3F5A47"`, `bild = "tomate.png"`, `tray_zeichen = "🍅"`.
- **Muster:** Ranken mit Blättern in zwei etwas helleren Grüntönen auf `#13221A`, 480 × 240 px, RGB ohne Alpha, 13 572 Byte, selbst erzeugt (Lizenz eigen). Kontrast bewusst gering, damit die Ziffern lesbar bleiben.
- **Tray-Zeichen:** 🍅 aus *Segoe UI Emoji* taugt als einfarbige Kontur: Bei 16–32 px ist es eine Tomate mit Stielansatz, auf heller und dunkler Taskleiste, auch gedimmt. Kein Ersatzzeichen nötig.
- **Dateien:** [`assets/tomate.toml`](../../../../assets/tomate.toml) (alle Felder, kurz kommentiert) und [`assets/tomate.png`](../../../../assets/tomate.png). Noch nicht eingebettet: Das ist Teil der Umsetzung von v1.2.0.
- **Prototyp:** Branch [`prototype/12-aussehen-tomate`](https://github.com/ckroeger/rusty-pomodoro-overlay/tree/prototype/12-aussehen-tomate) (`examples/prototyp_tomate.rs` erzeugt Muster und Tray-Vorschau, `prototyp-tomate/` hält Entwürfe und `tray-vorschau.png`).
