# Rusty Pomodoro Overlay

Ein persönlicher Pomodoro-Timer für **Windows 11**. Ein kleines, randloses Overlay zeigt die Restzeit der aktuellen Phase. Das Tray-Icon bietet dasselbe Menü wie ein Rechtsklick aufs Overlay. Eigene Themes gibt es als TOML-Dateien oder über den Theme-Editor.

**Installation, Bedienung, Einstellungen und Theme-Anleitung stehen auf der Projektseite:**
**<https://ckroeger.github.io/rusty-pomodoro-overlay/>** (Englisch, [Deutsch](https://ckroeger.github.io/rusty-pomodoro-overlay/de/))

Download: [neuestes Release](https://github.com/ckroeger/rusty-pomodoro-overlay/releases/latest)

## Bauen

Voraussetzung ist Rust ab 1.92 mit dem Ziel `x86_64-pc-windows-msvc` und das Windows SDK (bei den Visual Studio Build Tools mit „Desktopentwicklung mit C++“ dabei). Ohne SDK bricht der Build ab, weil `build.rs` App-Icon und Versionsinfo einbettet.

```
cargo install --path .
```

Das legt `%USERPROFILE%\.cargo\bin\rusty-pomodoro-overlay.exe` an. Klänge und App-Icon liegen fertig in `assets/`, erzeugt einmalig mit:

```
cargo run --example klaenge_erzeugen
cargo run --example app_icon_erzeugen
```

Den Installer baut [Inno Setup 6](https://jrsoftware.org/isinfo.php) nach `cargo build --release`:

```
iscc /DAppVersion=1.5.0 installer\rusty-pomodoro-overlay.iss
```

Das Ergebnis liegt unter `target\release\rusty-pomodoro-overlay-setup.exe`.

Die Projektseite (Astro Starlight) liegt in `site/` und braucht Node LTS:

```
cd site
npm ci
npm run dev
```

Wie die App sich verhalten soll, beschreibt die [SPEC](SPEC.md).

## Lizenzen

Die Schriften *Inter* und *JetBrains Mono* stehen unter der SIL Open Font License 1.1 (`assets/OFL-Inter.txt`, `assets/OFL-JetBrainsMono.txt`). In *Inter* sind die gleich breiten Ziffern (`tnum`) fest eingebaut.
