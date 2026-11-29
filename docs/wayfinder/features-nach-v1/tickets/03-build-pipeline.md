---
title: Build-Pipeline
labels: [wayfinder:grilling]
status: closed
assignee: ckr
blocked_by: []
---

# Build-Pipeline

## Question

Wie sieht die Build-Pipeline für v1.2.0 aus? Wo läuft sie (z. B. GitHub Actions auf `windows-latest`), was löst sie aus (Push, PR, Tag), welche Schritte laufen (`cargo test`, `cargo build --release`, ggf. `cargo fmt --check`, `cargo clippy`, `cargo tree -d`, Größenprüfung der Exe, Prüfung der Zeilenenden), und erzeugt ein Tag ein Release mit der Exe als Download? Ergebnis: Ablauf, der als Abschnitt „Build und Auslieferung“ in die SPEC übernommen werden kann.

## Kontext

- Bisher wird nur lokal mit `cargo build` / `cargo install` gebaut ([SPEC.md](../../../../SPEC.md)).
- Das Repo liegt auf GitHub (`origin`).
- Der Installer ([Windows-Installer](05-windows-installer.md)) soll womöglich in der Pipeline gebaut werden.

## Resolution

Entschieden im Grilling am 2026-11-29.

- **Wo und wann:** GitHub Actions auf `windows-latest`. Auslöser: Push auf `main`, Pull Request gegen `main`, Handstart (`workflow_dispatch`), Tag `v*`. Rust: stable, wie es der Runner mitbringt, keine feste Version.
- **Prüfungen bei jedem Lauf**, in dieser Reihenfolge, jede bricht bei einem Fehler ab:
  1. `cargo fmt --check`
  2. `cargo clippy --all-targets -- -D warnings`
  3. `cargo test` (enthält die Prüfung der Zeilenenden, `tests/zeilenenden.rs`)
  4. `cargo build --release`
  5. Release-Exe unter 6,5 MB (Nachtrag: 7 MB, angehoben in [Beispiel-Theme](07-beispiel-theme.md))
  6. `cargo tree -d` ohne doppelte `skrifa`/`vello_cpu`

  Punkte 5 und 6 fallen aus der manuellen Prüfliste (SPEC 13.2) weg.
- **Sicherheitslücken:** `cargo audit` (RustSec) bei jedem Lauf. Ein Fund ist nur eine Warnung, außer im Tag-Lauf: Dort bricht eine bekannte Lücke ab. „Unmaintained“-Hinweise bleiben überall Warnungen.
- **Läufe ohne Tag:** Die Release-Exe wird als Workflow-Artefakt hochgeladen (7 Tage Aufbewahrung, Version `0.0.0-dev`), ohne SBOM.
- **Version:** Das Tag ist die einzige Quelle. In `Cargo.toml` auf `main` steht fest `version = "0.0.0-dev"`, lokale Builds (`cargo run`, `cargo install --path .`) zeigen also „0.0.0-dev“. Im Tag-Lauf schreibt die Pipeline die Version aus dem Tag vor dem Build in `Cargo.toml` (und `Cargo.lock`) und committet sie nicht zurück. Die App zeigt sie wie bisher über `CARGO_PKG_VERSION` im Einstellungsfenster an.
- **Gültige Tags:** nur `v` + SemVer (`v1.2.0`, `v1.2.0-rc.1`), sonst Abbruch mit klarer Meldung. Das getaggte Commit muss auf `main` liegen, sonst Abbruch. Tags mit Vorab-Zusatz ergeben ein Pre-release.
- **Release (nur Tag):** nach allen Prüfungen ein GitHub-Release als **Entwurf (Draft)**. Anhänge: `rusty-pomodoro-overlay.exe`, SBOM im Format CycloneDX JSON aus `cargo-cyclonedx` (`rusty-pomodoro-overlay.cdx.json`, Crates des Release-Builds ohne Dev-Abhängigkeiten), `SHA256SUMS.txt`. Den Text erzeugt GitHub automatisch, veröffentlicht wird von Hand.
- **Ablauf für Releases:** Tag `vX.Y.Z` auf ein Commit auf `main` setzen und pushen, das Draft prüfen, veröffentlichen. `Cargo.toml` wird dafür nicht angefasst.
- **Nicht entschieden:** `cargo auditable`, SPDX, Signieren. Ob der Installer in dieser Pipeline gebaut wird, entscheidet [Windows-Installer](05-windows-installer.md).
