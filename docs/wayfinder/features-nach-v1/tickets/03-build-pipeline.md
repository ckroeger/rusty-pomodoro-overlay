---
title: Build-Pipeline
labels: [wayfinder:grilling]
status: open
assignee:
blocked_by: []
---

# Build-Pipeline

## Question

Wie sieht die Build-Pipeline für v1.2.0 aus? Wo läuft sie (z. B. GitHub Actions auf `windows-latest`), was löst sie aus (Push, PR, Tag), welche Schritte laufen (`cargo test`, `cargo build --release`, ggf. `cargo fmt --check`, `cargo clippy`, `cargo tree -d`, Größenprüfung der Exe, Prüfung der Zeilenenden), und erzeugt ein Tag ein Release mit der Exe als Download? Ergebnis: Ablauf, der als Abschnitt „Build und Auslieferung“ in die SPEC übernommen werden kann.

## Kontext

- Bisher wird nur lokal mit `cargo build` / `cargo install` gebaut ([SPEC.md](../../../../SPEC.md)).
- Das Repo liegt auf GitHub (`origin`).
- Der Installer ([Windows-Installer](05-windows-installer.md)) soll womöglich in der Pipeline gebaut werden.
