# SPEC: Rusty Pomodoro Overlay

Stand: 2026-11-30 · Status: **freigegeben** (v1.0.0 umgesetzt, v1.1.0 bis v1.5.0 ausgearbeitet)

Diese Spec beschreibt die App so, dass ein Agent oder ein Mensch jede Version **ohne Rückfragen** bauen kann. Sie ist ein **lebendes Dokument**: Sie beschreibt den Stand nach der letzten ausgearbeiteten Version, Änderungen stehen in den passenden Abschnitten. Was erst mit einer späteren Version kommt, trägt den Zusatz *(ab vX.Y.Z)*; ohne Zusatz gilt es seit v1.0.0. Welche Version was ändert, zeigt die Liste unten.

Begriffe in *Kursiv* stehen in [GLOSSARY.md](GLOSSARY.md) und werden genau so verwendet. Wie es zu den Entscheidungen kam, steht in den Wayfinder-Karten [Spec für Rusty Pomodoro Overlay](docs/wayfinder/pomodoro-overlay-spec/map.md) (v1.0.0) und [Features nach v1](docs/wayfinder/features-nach-v1/map.md) (v1.1.0 bis v1.5.0), warum die GUI-Technik gewählt wurde, im [ADR 0001](docs/adr/0001-eframe-egui-mit-glow.md).

Regel für Unklarheiten: **Was hier nicht steht, gehört nicht zur App.** Werte mit dem Zusatz *Richtwert* darf die Umsetzung anpassen, wenn das Ergebnis besser aussieht. Alles andere ist verbindlich.

## Versionen

Gebaut wird in dieser Reihenfolge, jede Version auf der vorigen. Zu jeder Version gehören die genannten Abschnitte, die automatischen Tests dazu (13.1) und ihre Punkte der Prüfliste (13.2).

| Version | Inhalt | Abschnitte |
|---|---|---|
| v1.0.0 | Overlay, Ablauf, Tray-Menü, Themes als Dateien, Einstellungsdatei und -fenster, Autostart | alle ohne Zusatz |
| v1.1.0 | **Theme-Editor** im Einstellungsfenster: alle Felder eines eigenen Themes ändern, jedes Theme als eigenes Theme kopieren, Bild wählen. Größengrenze der Exe 7 MB | 2.1, 2.2, 7.2, 7.3, 7.7, 8.5, 9, 10.4, 11.1, 11.3, 11.7, 12.1 |
| v1.1.1 | Update auf `tray-icon` 0.27 / `muda` 0.22 (behebt einen dauerhaft laufenden 15-ms-Timer nach dem Überfahren des Tray-Icons), Rust ab 1.92 | 2.1, 2.2, 11.6 |
| v1.2.0 | **Beispiel-Theme** *Tomate*: Die App legt es an, wenn sie beim Start den Theme-Ordner anlegt | 2.1, 2.3, 7.3, 8.1, 9, 10.1, 11.1, 11.3, 12.1 |
| v1.3.0 | **Build-Pipeline** auf GitHub Actions, Release-Entwürfe per Tag, Version nur noch aus dem Tag (`main` trägt `0.0.0-dev`) | 1, 2.1, 11.1, 14.1–14.3 |
| v1.3.1 | **App-Icon** in Exe, Fenstern und VERSIONINFO, Windows SDK als Build-Voraussetzung | 2.1–2.4, 8.5, 11.1, 12.1 |
| v1.4.0 | **Windows-Installer** (Inno Setup, pro Benutzer, ohne Admin) als Anhang jedes Releases; App trägt iGPU selbst ein | 1, 2.1, 10.3, 11.1, 12.1, 14.1–14.4 |
| v1.5.0 | **GitHub Page** mit Doku und Theme-Tutorial auf Englisch und Deutsch, README schrumpft, zwei Links im Einstellungsfenster | 7.7, 8.5, 11.1, 11.7, 12, 13.1, 14.2, 14.5 |

Hinweis zu v1.2.0: Das Beispiel-Theme kommt nur, wenn der Theme-Ordner beim Start fehlt. Wer schon einen Theme-Ordner hat, löscht ihn oder benennt ihn um, um *Tomate* zu bekommen.

---

## 1. Überblick

Ein persönlicher Pomodoro-Timer **nur für Windows 11**. Ein kleines, randloses *Overlay* zeigt die Restzeit der aktuellen *Phase*, ein Tray-Icon bietet dasselbe Menü wie ein Rechtsklick aufs Overlay. Es gibt einen klassischen *Zyklus* (Fokusphasen, kurze Pausen, lange Pause), *Immer-im-Vordergrund* und *Click-through* als Schalter, zwei *eingebaute Themes* und *eigene Themes* als Dateien.

**Verteilung:** bis v1.3.1 nur `cargo build --release` bzw. `cargo install --path .` (ab v1.3.0 dazu die Exe am GitHub-Release). *(ab v1.4.0)* Installer, nackte Exe und `cargo install`, siehe Abschnitt 14 „Build und Auslieferung“.

**Nicht vorgesehen** (siehe *Out of scope* der Karten): Linux/macOS, Statistiken, Aufgabenlisten, Synchronisierung, frei gestaltbare Overlay-Layouts, Klänge je Theme, globale Hotkeys, Windows-Toasts, gespeicherter Timer-Stand, einheitliche Deckkraft des ganzen Fensters, Themes im Einstellungsfenster löschen, englische App, winget, Microsoft Store, signierte Exe.

---

## 2. Technik

### 2.1 Crate und Build

- Eine **Binär-Crate** `rusty-pomodoro-overlay` (Exe `rusty-pomodoro-overlay.exe`), Edition 2024, kein Workspace, keine getrennte lib.
- Zielplattform `x86_64-pc-windows-msvc`. `#![windows_subsystem = "windows"]` in `main.rs` (kein Konsolenfenster).
- Release-Profil:

  ```toml
  [profile.release]
  lto = true
  codegen-units = 1
  strip = true
  panic = "abort"
  ```

- Grenze für die Größe der Release-Exe: unter 6,5 MB (gemessene Summe der Spikes etwa 5,1 MB, dazu zwei Schriften mit zusammen etwa 0,6 MB). *(ab v1.1.0)* unter **7 MB**, also 7 000 000 Byte wie in der Pipeline (v1.0.0 lag bei 6 484 992 B, es blieben nur etwa 15 KB Luft; der Theme-Editor mit Farbwähler und Dialog „Öffnen“ bringt v1.1.0 auf 6 652 928 B). *(ab v1.3.0)* Die Pipeline prüft die Grenze (Abschnitt 14.2).
- *(ab v1.1.1)* Mindest-Rust-Version 1.92: `rust-version = "1.92"` in `Cargo.toml`.
- **Version:** bis v1.2.0 steht sie von Hand in `Cargo.toml`, getaggt wird `vX.Y.Z` von Hand. *(ab v1.3.0)* Das Tag ist die einzige Quelle: Auf `main` steht fest `version = "0.0.0-dev"`, lokale Builds zeigen also „0.0.0-dev“, nur der Tag-Lauf der Pipeline setzt die echte Version (Abschnitt 14.3). Die App zeigt sie wie bisher über `CARGO_PKG_VERSION` im Einstellungsfenster.
- *(ab v1.3.1)* **Build-Voraussetzung Windows SDK:** `build.rs` bettet App-Icon und VERSIONINFO mit `winresource` ein (Abschnitt 2.4). Dafür braucht es `rc.exe` aus dem Windows SDK (bei Visual Studio Build Tools mit „Desktopentwicklung mit C++“ dabei). Fehlt es, **bricht der Build ab**, es gibt keinen Rückfall ohne Icon.
- *(ab v1.4.0)* **iGPU eintragen:** Gleich nach der Einzelinstanz-Prüfung und vor dem OpenGL-Kontext schreibt die App für den Pfad der laufenden Exe `GpuPreference=1;` (*Energiesparmodus*, derselbe Wert wie Einstellungen → Grafik) unter `HKCU\Software\Microsoft\DirectX\UserGpuPreferences`, **nur wenn für diesen Pfad noch kein Wert existiert**. Eine eigene Wahl bleibt also, auch *Hohe Leistung*. Fehler bleiben still. Grund: Ohne Eintrag wählt der Treiber auf Hybrid-Laptops für OpenGL die dGPU, und die Durchsicht geht verloren (Abschnitt 12.1). Gilt für alle Wege (Installer, portabel, `cargo install`, `cargo run`), weil jeder Pfad seinen eigenen Eintrag braucht.

### 2.2 Abhängigkeiten

Geprüft gegen crates.io am 2026-11-26.

| Crate | Version | Features | Wofür |
|---|---|---|---|
| `eframe` | `0.37` | `default-features = false`, `["glow", "default_fonts"]` | Fenster, Rendering, egui |
| `egui` | über eframe | | UI |
| `raw-window-handle` | `0.6` | | HWND aus `eframe::Frame` |
| `tray-icon` | `0.26`, *(ab v1.1.1)* `0.27` | `default-features = false` | Tray-Icon, Tooltip |
| `muda` | `0.21`, *(ab v1.1.1)* `0.22` (über `tray-icon` re-exportiert, `tray_icon::menu`) | | natives Menü |
| `windows-sys` | `0.61` | siehe unten | Plattform |
| `image` | `0.25` | `default-features = false`, `["jpeg", "png"]` | Hintergrundbild |
| `skrifa` | `0.44` | `["std", "autohint_shaping"]` (wie `epaint` 0.37) | Glyphen fürs Tray-Zeichen |
| `vello_cpu` | `0.2` | `["std", "u8_pipeline", "f32_pipeline"]` (wie `epaint` 0.37) | Glyphen rastern |
| `toml_edit` | `0.25` | | Einstellungsdatei und Themes lesen und schreiben |
| `winresource` | `0.1` (*Build-Abhängigkeit*, ab v1.3.1) | `default-features = false` | App-Icon und VERSIONINFO in die Exe (Abschnitt 2.4) |

Hinweise:
- *(ab v1.1.1)* Update auf `tray-icon` 0.27 / `muda` 0.22 ([Recherche](docs/wayfinder/features-nach-v1/research/02-tray-icon-muda-update.md)): Einzige Codeänderung ist `MenuEvent::set_event_handler`, es nimmt jetzt `Option<Arc<dyn Fn(MenuEvent) + Send + Sync>>`; in `tray.rs` den Closure in `Arc::new(…)` packen. Alle anderen genutzten APIs bleiben gleich, `cargo tree -d` wie v1.0.0, die Exe wird etwa 2 KB kleiner. Gewinn: Unter Windows lief nach dem Überfahren des Tray-Icons ein 15-ms-Timer dauerhaft weiter und weckte den Haupt-Thread; 0.27 stoppt ihn.
- `winresource` ohne Standard-Features bringt nur `version_check` mit und keine neuen Einträge in `cargo tree -d`. Nicht `embed-resource` (vier neue Duplikate, keine automatische VERSIONINFO).
- `skrifa` und `vello_cpu` müssen **genau die Versionen und Features von `epaint`** haben, sonst landen sie doppelt im Baum. Bei jedem egui-Update nachziehen (`cargo tree -d` muss für beide leer sein).
- Kein Crate darf `NvOptimusEnablement`/`AmdPowerXpressRequestHighPerformance` exportieren oder `nvapi`/`nvcuda`/`opencl` statisch einbinden.
- Verboten: `rodio`, `notify`, `windows` (windows-rs), Logging-Crates, `serde` für die Einstellungsdatei (gelesen wird mit `toml_edit`).

`windows-sys`-Features: `Win32_Foundation`, `Win32_System_Threading` (Mutex, Event), `Win32_Security` (nötig für `CreateMutexW`/`CreateEventW`), `Win32_Graphics_Dwm` (Ecken, Rahmen), `Win32_UI_Input_KeyboardAndMouse` (`GetAsyncKeyState`), `Win32_System_Registry` (Autostart), `Win32_UI_Shell` (`SHQueryUserNotificationState`, `ShellExecuteW`, `SetWindowSubclass`), `Win32_Media_Audio` (`PlaySoundW`), `Win32_UI_WindowsAndMessaging` (Fensterstile, `SetWindowPos`, `ShowWindow`, `MessageBoxW`, `GetSystemMetricsForDpi`), `Win32_Graphics_Gdi` (`MonitorFromRect`, `GetMonitorInfoW`), `Win32_UI_HiDpi` (`GetDpiForWindow`), *(ab v1.1.0)* `Win32_UI_Controls_Dialogs` (`GetOpenFileNameW` für *Bild wählen …*). Fehlt beim Bauen ein Feature, wird es ergänzt.

### 2.3 Eingebettete Dateien

| Datei | Inhalt |
|---|---|
| `assets/fokus_endet.wav` | Klang *Fokusphase endet* |
| `assets/pause_endet.wav` | Klang *Pause endet* |
| `assets/einstellungen.toml` | kommentierte Vorlage der Einstellungsdatei (Abschnitt 8.2) |
| `assets/Inter-Regular-tnum.ttf` | Schrift *Inter* mit fest eingebauten gleich breiten Ziffern |
| `assets/JetBrainsMono-Regular.ttf` | Schrift *JetBrains Mono* |
| `assets/OFL-Inter.txt`, `assets/OFL-JetBrainsMono.txt` | Lizenztexte (SIL Open Font License 1.1) |
| `assets/tomate.toml`, `assets/tomate.png` | *(ab v1.2.0)* Beispiel-Theme *Tomate* (Abschnitt 7.3), Muster selbst erzeugt, Lizenz eigen |
| `assets/app-icon-256.png` | *(ab v1.3.1)* App-Icon als Fenstersymbol (Abschnitt 2.4) |

*(ab v1.3.1)* Nicht über `include_bytes!`, sondern als Windows-Ressource eingebettet: `assets/app-icon.ico` (Abschnitt 2.4).

Die Klänge sind selbst erzeugt, damit es keine Lizenzfragen gibt: WAV, PCM 16 bit, mono, 22 050 Hz, Sinustöne mit Amplitude 0,5 und 10 ms Ein-/Ausblenden je Ton.
- *Fokusphase endet*: 880 Hz, dann 660 Hz, je 180 ms, 60 ms Stille dazwischen (fallend: „ausruhen“).
- *Pause endet*: 660 Hz, 880 Hz, 1100 Hz, je 150 ms, 50 ms Stille dazwischen (steigend: „los geht’s“).

Erzeugt werden sie einmalig mit `examples/klaenge_erzeugen.rs` (ohne zusätzliche Crates, schreibt die WAV-Kopfdaten selbst), die fertigen Dateien liegen im Repo.

**Schriften:** Ein Theme wählt eine von drei Schriften (Abschnitt 7.1). Alle haben gleich breite Ziffern 0–9 und `+`, die Anzeige zappelt also nicht:

| Schlüssel | Schrift | Herkunft |
|---|---|---|
| `ubuntu` | Ubuntu Light | `default_fonts` von egui, keine Zusatzdatei (Voreinstellung) |
| `inter` | Inter Regular, `tnum` eingefroren | Inter 4.x (eingecheckt: 4.1, `extras/ttf/Inter-Regular.ttf`) von github.com/rsms/inter. *Inter* hat von sich aus proportionale Ziffern; ob egui das Feature `tnum` anwendet, ist nicht gesichert. Deshalb wird es einmalig fest eingebaut: `pyftfeatfreeze -f tnum -S -U Tnum Inter-Regular.ttf assets/Inter-Regular-tnum.ttf` (Paket `opentype-feature-freezer`). |
| `jetbrains_mono` | JetBrains Mono Regular | 2.x (eingecheckt: 2.304) von github.com/JetBrains/JetBrainsMono, ist ohnehin gleichbreit |

- Dass die Ziffern und `+` in den beiden Dateien gleich breit sind, prüft ein Test in `schriften.rs` (Vorschubbreiten über `skrifa`).
- Eingebunden über `egui::FontDefinitions` als eigene Familien `FontFamily::Name("inter")` bzw. `("jetbrains_mono")`, jeweils mit den egui-Standardschriften als Rückfall. Das Overlay nutzt für Zeit und Phasenwort die Familie des aktiven Themes. Das Einstellungsfenster bleibt bei der egui-Standardschrift.
- *(ab v1.1.0)* **Symbole und Emoji:** `default_fonts` von egui enthält seit 0.37 keine Emoji-Schriften mehr (die stecken im Feature `monochrome_emoji_fonts`, etwa +740 KB). Stattdessen hängt die App an jede Familie zuletzt *Segoe UI Symbol* und *Segoe UI Emoji* an, dieselben Dateien wie fürs Tray-Icon (Abschnitt 7.6): einmal beim Start gelesen, mit dem Tray geteilt, einfarbig. So erscheinen ⚠ und das Tray-Zeichen im Einstellungsfenster. Fehlt eine der Dateien, fällt sie weg.
- Pausen- und Startsymbol werden als Formen gezeichnet, nicht als Zeichen.

### 2.4 App-Icon *(ab v1.3.1)*

Das *App-Icon* ist fest und hängt weder von Phase noch Theme ab. Das *Tray-Icon* bleibt, wie es ist (Abschnitt 7.6): Es zeigt die Phase, das App-Icon die App. Entstanden im [Prototyp](https://github.com/ckroeger/rusty-pomodoro-overlay/tree/prototype/08-app-icon/prototype/08-app-icon) (Variante E).

- **Motiv:** rostfarbenes Zahnrad `#B7410E` (allgemein, nicht das Rust-Logo) mit hellem Zifferblatt `#F4EDE6`, roter Fokus-Torte `#E5534B` über 150° und dunklem Zeiger mit Nabe `#1E1E1E`.
- **Zwei Zeichnungen:** ab 32 px die volle (10 Zähne, Zeiger, Nabe); für 16, 20 und 24 px eine vereinfachte (8 breitere Zähne, schmalerer Ring, größeres Zifferblatt, nur die Torte, kein Zeiger). Maße als Vorlage im Prototyp (`VARIANTS.D` für die volle, `VARIANTS.E.small` für die vereinfachte, viewBox 256).
- **`assets/app-icon.ico`** mit den Größen 16, 20, 24, 32, 40, 48, 64 und 256 px. 256 als PNG, die übrigen als 32-bit-BMP (BGRA mit AND-Maske), wie Windows es erwartet. Dazu **`assets/app-icon-256.png`**.
- **Erzeugung:** einmalig mit `examples/app_icon_erzeugen.rs` (`cargo run --example app_icon_erzeugen`), gleiches Muster wie `klaenge_erzeugen.rs`, nur mit vorhandenen Crates: `vello_cpu` rastert die als Pfade beschriebenen Zeichnungen, `image` schreibt PNG, den `.ico`-Container schreibt das Beispiel selbst. Beide Dateien sind eingecheckt, die Quelle des Motivs ist der Code. Nicht bei jedem Build erzeugt.
- **Einbetten:** `build.rs` mit `winresource`, `set_icon("assets/app-icon.ico")`, nur für `windows`-Ziele. Die Exe wird etwa 88 KB größer (gemessen mit v1.3.1: `.ico` 59 KB, PNG fürs Fenstersymbol 16 KB, VERSIONINFO).
- **VERSIONINFO** (in `build.rs` gesetzt): *FileDescription* und *ProductName* „Rusty Pomodoro Overlay“, *CompanyName* `ckroeger`, *LegalCopyright* `© ckroeger`, *OriginalFilename* `rusty-pomodoro-overlay.exe`, Sprache neutral. Die Version kommt automatisch aus `CARGO_PKG_VERSION`: ein Tag ergibt z. B. `1.3.1`, `main` den Text `0.0.0-dev` und die Zahl 0.0.0.0 (kein Fehler).
- **Fenstersymbol:** `with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/app-icon-256.png")))` am Haupt-Viewport. Das ersetzt das egui-Logo, das eframe sonst ungefragt aufs erste aktive Fenster setzt; das Einstellungsfenster erbt es vom Eltern-Viewport. Das Overlay erscheint weiter nicht in Taskleiste und Alt+Tab. Das PNG steckt damit ein zweites Mal in der Exe (etwa 16 KB).
- **Nur bei Unschärfe** (Prüfliste): winit setzt per `with_icon` nur `ICON_SMALL`. Ist das Icon in der Taskleiste unscharf, lädt die App es mit `LoadImageW` aus der Exe-Ressource und setzt es per `WM_SETICON` (`ICON_BIG` und `ICON_SMALL`) auf den HWND des Einstellungsfensters.
- **Weiterverwendung:** Der Installer nimmt das Icon der Exe (Abschnitt 14.4), die Projektseite `assets/app-icon-256.png` als Logo und Favicon (Abschnitt 14.5).

---

## 3. Phasenablauf

### 3.1 Phasen und Zyklus

- *Phasen*: *Fokusphase*, kurze Pause, lange Pause.
- Ein *Zyklus* besteht aus *n* Fokusphasen (*Fokusphasen pro Zyklus*). Nach jeder Fokusphase außer der letzten folgt eine kurze Pause, nach der letzten die lange Pause. Danach beginnt ein neuer Zyklus mit Fokusphase 1. Bei *n* = 1 folgt auf jede Fokusphase die lange Pause.
- Einstellungen und Voreinstellungen:

  | Wert | Bereich | Voreinstellung |
  |---|---|---|
  | Dauer Fokusphase | 1–180 ganze Minuten | 25 |
  | Dauer kurze Pause | 1–180 ganze Minuten | 5 |
  | Dauer lange Pause | 1–180 ganze Minuten | 15 |
  | Fokusphasen pro Zyklus | 1–12 | 4 |
  | Pause automatisch starten (Fokus→Pause) | an/aus | an |
  | Fokus automatisch starten (Pause→Fokus) | an/aus | aus |

### 3.2 Zustände

Die aktuelle Phase ist immer in genau einem Zustand:
- *läuft*: Die Restzeit läuft ab.
- *angehalten*: Die Restzeit steht und bleibt erhalten.
- *bereit*: Die Phase steht fest, es ist noch keine Zeit von ihr verstrichen. Ist *bereit* durch Ablauf der vorigen Phase entstanden, läuft die *Überzeit* mit.

Beim App-Start ist immer Fokusphase 1 *bereit*, ohne Überzeit. Es wird **kein Timer-Stand gespeichert**.

### 3.3 Übergänge

| Auslöser | aus | nach | Hinweis |
|---|---|---|---|
| *Primäraktion* „Starten“ | *bereit* | *läuft* (volle Dauer) | nein |
| *Primäraktion* „Anhalten“ | *läuft* | *angehalten* | nein |
| *Primäraktion* „Fortsetzen“ | *angehalten* | *läuft* | nein |
| Restzeit läuft ab | *läuft* | nächste Phase: *läuft*, wenn der Auto-Start-Schalter dieser Richtung an ist, sonst *bereit* mit Überzeit ab dem Ablaufzeitpunkt | **ja** |
| *Überspringen* | jeder Zustand | nächste Phase: *läuft* oder *bereit* nach dem Auto-Start-Schalter, **ohne** Überzeit | nein |
| *Phase zurücksetzen* | jeder Zustand | dieselbe Phase *bereit*, Dauer nach aktueller Einstellung, ohne Überzeit; *Zyklus-Fortschritt* bleibt | nein |
| *Neu beginnen* | jeder Zustand | neuer Zyklus, Fokusphase 1 *bereit*, ohne Überzeit, alle aktuellen Einstellungen | nein |

- Eine übersprungene Fokusphase zählt für den *Zyklus-Fortschritt* wie eine abgelaufene.
- „Richtung“: Fokusphase → kurze oder lange Pause nutzt *Pause automatisch starten*, kurze oder lange Pause → Fokusphase nutzt *Fokus automatisch starten*.
- Die *Überzeit* ist nur eine Anzeige. Sie wirkt nicht auf den Ablauf.

### 3.4 Zeitbasis

- Grundlage ist `std::time::Instant`. Unter Windows zählt es Standby und Ruhezustand mit (im Spike gemessen), also läuft der Ablauf wie mit der Wanduhr. Sperren (Win+L) hat keine Wirkung. Es gibt kein automatisches Anhalten.
- Restzeit und Überzeit werden **immer aus Zeitpunkten berechnet** (`ende - jetzt`, `jetzt - abgelaufen_um`) und nie durch Zählen von Takten. Grund: Bei offenem nativem Menü steht die Event-Loop sekundenlang, und sichtbar kommen beliebig viele Zusatzaufrufe.
- **Nachholen:** Hat ein Zeitsprung (Standby) dazu geführt, dass eine oder mehrere Phasen abgelaufen sind, rechnet der nächste Takt den Stand so nach, als wäre die App wach gewesen (über automatische Übergänge hinweg, mit den echten Ablaufzeitpunkten). Endet das Nachrechnen in *bereit*, beginnt die Überzeit am Ablaufzeitpunkt der letzten abgelaufenen Phase. Es entsteht **genau ein** Ereignis `PhaseAbgelaufen` für den **letzten** Übergang.

### 3.5 Geänderte Werte

- Die Auto-Start-Schalter gelten **sofort** (für den nächsten Übergang).
- Eine geänderte Dauer gilt ab der **nächsten Phase dieses Typs**. Eine Phase in *läuft* oder *angehalten* behält ihre Dauer. Eine Phase in *bereit* hat noch nicht begonnen und übernimmt die neue Dauer **sofort**.
- *Fokusphasen pro Zyklus* gilt ab dem **nächsten Zyklus**. Steht der aktuelle Zyklus noch ganz am Anfang (Fokusphase 1 *bereit*, nichts erledigt), gilt der neue Wert sofort.
- *Phase zurücksetzen* übernimmt die neue Dauer, *Neu beginnen* alle neuen Werte.

---

## 4. Bedienung

### 4.1 Wege

- **Overlay:** Linksklick, Ziehen, Rechtsklick, `Strg`+Mausrad, lokale Tasten.
- **Tray-Icon:** Links- und Rechtsklick öffnen das Menü, der Tooltip zeigt den Stand.
- **Keine globalen Hotkeys.**

### 4.2 Maus auf dem Overlay

- **Linksklick** ohne Bewegung (Schwelle 4 logische Pixel, *Richtwert*) löst die *Primäraktion* aus: aus *bereit* Starten, aus *läuft* Anhalten, aus *angehalten* Fortsetzen.
- **Ziehen** über die Schwelle hinaus verschiebt das Overlay (`ViewportCommand::StartDrag`), frei und ohne Einrasten. Nach dem Loslassen wird es in den Arbeitsbereich geschoben (Abschnitt 5.6).
- **Rechtsklick** öffnet das gemeinsame Menü an der Mausposition.
- **`Strg`+Mausrad** ändert die Größe (Abschnitt 5.5).
- Hovern bewirkt nichts (kein Tooltip, keine Hervorhebung).

### 4.3 Lokale Tasten

Nur wenn das Overlay den Fokus hat, fest, nicht konfigurierbar:
- `Leertaste`: *Primäraktion*.
- `Umschalt+F10` oder `Menütaste`: öffnet das Menü an der **oberen linken Ecke** des Overlays. (`Umschalt+F10` kommt in egui nur als Loslassen an: `key_released(F10)` mit gedrückter Umschalttaste prüfen. Die Menütaste kommt als `egui::Key::Menu`.)
- `Esc` schließt das offene Menü (erledigt Windows).
- Überspringen, Phase zurücksetzen, Neu beginnen und Beenden haben **bewusst kein Kürzel**.

### 4.4 Das gemeinsame Menü

Ein einziges natives `muda::Menu`. Es hängt am Tray-Icon (`with_menu`, `with_menu_on_left_click(true)`), das Overlay öffnet **dasselbe** Menü mit `show_context_menu_for_hwnd`. Einträge in dieser Reihenfolge:

```
⚠ <Fehlerzeile>               (nur bei Fehlern, siehe 9)
─────────                      (nur bei Fehlern)
<Primäraktion>                 Starten / Anhalten / Fortsetzen
Überspringen
Phase zurücksetzen
Neu beginnen
─────────
[✓] Immer im Vordergrund
[ ] Click-through
[✓] Overlay anzeigen
[✓] Ton
Theme ▸
Einstellungen …
─────────
Beenden
```

- **Ausgegraut** ist ein Eintrag, wenn er den Stand nicht ändern würde:
  - *Phase zurücksetzen*: wenn die Phase *bereit* ist, ihre Dauer der aktuellen Einstellung entspricht und keine Überzeit läuft.
  - *Neu beginnen*: wenn Fokusphase 1 *bereit* ist, ohne Überzeit, ohne erledigte Fokusphase.
  - *Primäraktion* und *Überspringen* sind nie ausgegraut.
- **Keine Rückfragen**, auch nicht bei *Neu beginnen* und *Beenden*.
- Häkchen: `muda` schaltet ein Häkchen beim Klick selbst um. Die App setzt danach **alle** Einträge aus ihrem Zustand neu (`Menuemodell`, Abschnitt 11.4).
- *Click-through* lässt sich über beide Wege einschalten. Ausschalten geht praktisch nur über das Tray-Icon, weil das Overlay dann keine Klicks bekommt.
- *Overlay anzeigen*: Ausgeblendet läuft der Ablauf weiter, erreichbar bleibt die App über das Tray-Icon.
- *Ton* ist derselbe Schalter wie im Einstellungsfenster.
- *Theme ▸* siehe Abschnitt 7.4, *Einstellungen …* siehe Abschnitt 8.5, *Beenden* siehe Abschnitt 10.4.
- Popup-Menüs sind nativ und hell, sie folgen dem Theme nicht.

### 4.5 Tray-Tooltip

Eine Zeile im Format des Overlays, jede Sekunde neu gesetzt (auch bei ausgeblendetem Overlay):

| Lage | Tooltip |
|---|---|
| Fokusphase 3 von 4 läuft | `Fokus 3/4 · läuft · 12:34` |
| kurze Pause nach Fokusphase 2, angehalten | `Pause nach 2/4 · angehalten · 03:10` |
| lange Pause bereit mit Überzeit | `Lange Pause · bereit · +07:00` |
| Fokusphase 1 bereit ohne Überzeit | `Fokus 1/4 · bereit · 25:00` |

Bei Fehlern in den Einstellungen kommt eine zweite Zeile `⚠ Fehler in den Einstellungen` dazu. Der Tooltip bleibt unter 128 Zeichen.

---

## 5. Overlay

### 5.1 Fenster

- Randlos (`with_decorations(false)`), transparent (`with_transparent(true)`, `clear_color` = `[0, 0, 0, 0]`), nicht in der Größe ziehbar (`with_resizable(false)`).
- **Alpha pro Pixel:** Nur der Hintergrund ist durchsichtig, Ziffern, Punkte, Balken und Symbole sind immer deckend. Keine einheitliche Fenster-Deckkraft.
- **Keine Taskleisten-Schaltfläche, nicht in Alt+Tab:** `WS_EX_TOOLWINDOW` am HWND (über `plattform`), dazu `with_taskbar(false)`. winit setzt den erweiterten Stil bei jeder eigenen Änderung (Immer-im-Vordergrund, Click-through, Sichtbarkeit) komplett neu und lässt `WS_EX_TOOLWINDOW` dabei weg. Deshalb fängt die Unterklasse der Fensterprozedur (dieselbe wie für `WM_ENDSESSION`, Abschnitt 10.4) `WM_STYLECHANGING` für `GWL_EXSTYLE` ab und erzwingt dort `WS_EX_TOOLWINDOW` ohne `WS_EX_APPWINDOW`.
- **Ecken und Rahmen:** Die Ecken rundet Windows 11 (`DWMWA_WINDOW_CORNER_PREFERENCE` = `DWMWCP_ROUND`), die helle Rahmenlinie von Windows ist aus (`DWMWA_BORDER_COLOR` = `DWMWA_COLOR_NONE`). Das Overlay zeichnet seine Fläche eckig. Selbst gezeichnete runde Ecken gehen nicht: Pixel außerhalb davon erscheinen schwarz statt durchsichtig (gesehen auf NVIDIA RTX A2000 mit Intel UHD, Ursache unbekannt).
- **Nimmt sich nie selbst den Fokus**: nicht beim Start, nicht beim Phasenwechsel, nicht beim Einblenden. Das Fenster wird unsichtbar erzeugt (`with_visible(false)`, `with_active(false)`) und im ersten `logic`-Aufruf positioniert. Zeigen tut es eframe nach dem ersten Bild selbst; wegen `with_active(false)` geschieht das ohne Aktivierung (`SW_SHOWNOACTIVATE`). Jedes spätere Ein- und Ausblenden läuft **nur** über `plattform` (`ShowWindow(SW_SHOWNOACTIVATE)` bzw. `SW_HIDE`), **nie** über `ViewportCommand::Visible`: winit zeigt ab dem zweiten Mal mit `SW_SHOW` und nimmt damit den Fokus, und sein eigener Merker käme aus dem Takt. Die App vergleicht in jedem Takt den Sollwert mit `IsWindowVisible`; so wird ein beim Start ausgeblendetes Overlay nach dem ersten Bild wieder versteckt (es kann ein Bild lang aufblitzen). Den Fokus bekommt das Overlay nur durch Klick, Ziehen oder Rechtsklick.
- **Immer-im-Vordergrund** über `ViewportCommand::WindowLevel(AlwaysOnTop | Normal)`, auch zur Laufzeit. Voreinstellung an.
- **Click-through** über `ViewportCommand::MousePassthrough(true/false)`, **erst zur Laufzeit** gesetzt, nie im `ViewportBuilder` (Workaround für egui #2537). Beim Start immer aus, wird nicht gespeichert. Bei aktivem Click-through wirken Mausrad und Klicks nicht.
- **Alt+F4** auf dem Overlay wird verworfen: Kommt `close_requested` ohne gesetztes `beenden`-Flag, sendet die App `ViewportCommand::CancelClose`.

### 5.2 Elemente und Aufbau

Grundgröße bei 100 %: **180 × 90 logische Pixel** (*Richtwert*). Die Ecken rundet Windows (Abschnitt 5.1, 8 px bei 96 dpi, mit der Anzeigeskalierung, aber nicht mit der Skalierung des Overlays); der Balken hält 10 px Abstand zu den Seiten. Von oben nach unten:

1. **Zeit**, groß und mittig, etwa 40 px Schrifthöhe (*Richtwert*). Links davon bei *angehalten* das Pausensymbol (zwei senkrechte Balken), bei *bereit* das Startsymbol (Dreieck nach rechts), in der Farbe der Zeit.
2. **Phasenwort** darunter, etwa 13 px (*Richtwert*), in der *Akzentfarbe*: „Fokus“, „Pause“, „Lange Pause“.
3. **Zyklus-Punkte** auf einer Zeile, mittig.
4. **Fortschrittsbalken** am unteren Rand, etwa 3 px hoch (*Richtwert*), über die ganze Breite.

Der Zustand hat kein eigenes Element. Das Layout ist fest.

### 5.3 Zeitformat

- Immer `MM:SS`. Die Minuten dürfen mehr als zwei Stellen haben (`180:00`).
- Restzeit wird **aufgerundet** auf ganze Sekunden: Start bei `25:00`, `00:00` erst im Moment des Ablaufs.
- Überzeit mit `+` davor, **abgerundet**: beginnt bei `+00:00`, z. B. `+125:30`.

### 5.4 Darstellung je Zustand

| Zustand | Zeit | Symbol | Phasenwort, Punkte | Balken |
|---|---|---|---|---|
| *läuft* | Restzeit, normal | – | normal | Anteil verstrichen, Akzentfarbe |
| *angehalten* | Restzeit, gedimmt | Pause, gedimmt | gedimmt | Anteil verstrichen, gedimmt |
| *bereit* ohne Überzeit | volle Dauer, gedimmt | Start, gedimmt | gedimmt | leer |
| *bereit* mit Überzeit | Überzeit `+MM:SS`, **nicht gedimmt** | Start, nicht gedimmt | Farbe und Wort der aktuellen (nächsten) Phase, normal | leer |

- **Gedimmt** heißt: die Farbe wird zu 50 % (*fester Faktor*, gleich für alle Themes) mit der RGB-Farbe von `hintergrund` gemischt.
- **Zyklus-Punkte:** ein Punkt je Fokusphase des aktuellen Zyklus. **Voll** (`vordergrund`) für eine erledigte Fokusphase, **hervorgehoben** (Ring in der Akzentfarbe, innen leer) für die aktuelle Fokusphase, **leer** (`gedaempft`) für eine offene. In Pausen ist kein Punkt hervorgehoben. Bei bis zu 12 Punkten werden sie kleiner, damit sie in eine Zeile passen. Beispiele bei 4: Fokusphase 1 `◐○○○`, kurze Pause nach 2 `●●○○`, Fokusphase 3 `●●◐○`, lange Pause `●●●●`.
- **Fortschrittsbalken:** Spur in `gedaempft`, Füllung in der Akzentfarbe, Anteil `0.0..=1.0` der verstrichenen Phasendauer.

### 5.5 Größe

- Skalierung **50 % bis 300 %**, Voreinstellung 100 %, nur über **`Strg`+Mausrad**: **10 % pro Rastung**, proportional (inklusive Schrift, gleiches Seitenverhältnis), um die **Mitte** des Overlays herum. Kein Regler, keine Ziehränder.
- Umsetzung: `overlay::zeichnen` bekommt den Faktor und skaliert Maße und Schriftgrößen selbst; neue Fenstergröße = Grundgröße × Skalierung × DPI-Faktor. Kein `ctx.set_zoom_factor`: Der Zoom gilt in egui für alle Viewports und träfe auch das Einstellungsfenster. Die Abstände des Balkens zu den Ecken skalieren nicht mit, weil Windows die Ecken rundet. Danach wird das Overlay in den Arbeitsbereich geschoben (Abschnitt 5.6).
- Die Windows-Anzeigeskalierung (DPI) wird beachtet (Per-Monitor-DPI wie in winit).
- Die Skalierung wird gespeichert (verzögert, Abschnitt 8.3).

### 5.6 Position

- **Erster Start** (kein Wert `position` in der Datei): unten rechts im **Arbeitsbereich des Hauptmonitors** (ohne Taskleiste), 24 logische Pixel Abstand zu rechtem und unterem Rand.
- Gespeichert wird die obere linke Ecke in **physischen Pixeln des virtuellen Bildschirms**. Gesetzt und gelesen wird die Lage über `SetWindowPos`/`GetWindowRect` am HWND (über `plattform`), nicht über egui-Koordinaten, damit gemischte DPI keine Umrechnungsfehler erzeugt.
- **In den Arbeitsbereich schieben:** Liegt das Overlay nicht vollständig im Arbeitsbereich eines Monitors, wird es in den Arbeitsbereich des nächstgelegenen Monitors (`MonitorFromRect(MONITOR_DEFAULTTONEAREST)`) geschoben. Liegt es auf keinem Monitor mehr (`MONITOR_DEFAULTTONULL`), kommt es an die Startposition.
- Geprüft wird **im Sekundentakt** und nach jedem Ziehen und Skalieren, solange keine Maustaste gedrückt ist. So greift die Regel auch, wenn ein Monitor abgesteckt oder die Auflösung geändert wird. Ändert sich die Position, geht sie verzögert in die Einstellungsdatei.

---

## 6. Hinweis bei Phasenwechsel

### 6.1 Auslöser

Ein *Hinweis* kommt **nur, wenn die Restzeit einer Phase abläuft** (Ereignis `PhaseAbgelaufen`), egal ob die nächste Phase automatisch startet oder *bereit* ist. Kein Hinweis beim Überspringen, Starten, *Phase zurücksetzen* oder *Neu beginnen*. Nach dem Nachholen (Standby) kommt genau ein Hinweis, sofort, mit Klang und Farbe des letzten Übergangs.

### 6.2 Kanäle

1. **Ton** (Schalter *Ton*, Voreinstellung an):
   - Endet eine Fokusphase: `fokus_endet.wav`. Endet eine kurze oder lange Pause: `pause_endet.wav`.
   - Abgespielt mit `PlaySoundW(BUFFER.as_ptr(), 0, SND_MEMORY | SND_ASYNC | SND_NODEFAULT)` auf einen `static … = include_bytes!(…)`-Puffer, **ohne** `SND_SYSTEM` (dann erscheint die App im Lautstärkemixer). Kein eigener Thread, der Rückgabewert wird ignoriert. Kein eigener Lautstärkeregler.
   - **Nicht stören:** Direkt vor dem Ton fragt die App `SHQueryUserNotificationState` ab (jedes Mal neu, nicht zwischenspeichern). Kein Ton bei `QUNS_BUSY`, `QUNS_RUNNING_D3D_FULL_SCREEN` und `QUNS_PRESENTATION_MODE`. Bei allen anderen Werten und bei Fehlern wird gespielt. *Bitte nicht stören* von Windows 11 ist nicht dokumentiert abfragbar und wird ignoriert.
2. **Aufblinken im Overlay** (Schalter *Signal im Overlay*, Voreinstellung an): dreimal, insgesamt 2 s. Der Wert `aufblinken(jetzt)` läuft in drei gleich langen Pulsen jeweils als `sin²` von 0 auf 1 und zurück. Die Hintergrundfläche wird mit diesem Wert × 60 % (*Richtwert*) zur Akzentfarbe der **neuen** Phase gemischt. Danach normale Anzeige. Es blinkt auch bei aktivem Click-through. Bei *bereit* blinkt nichts dauerhaft.
3. **Tray-Icon je Phase:** immer aktiv, nicht abschaltbar (Abschnitt 7.5).

### 6.3 Einblenden

Schalter *Overlay bei Phasenwechsel einblenden* (Voreinstellung aus). Ist er an und das Overlay *ausgeblendet*, wird es beim Hinweis eingeblendet (ohne Fokus), blinkt auf (wenn *Signal im Overlay* an ist) und bleibt sichtbar. *Overlay anzeigen* wird dabei auf an gesetzt und gespeichert.

---

## 7. Theming

### 7.1 Felder eines Themes

| Feld | Typ | Bedeutung |
|---|---|---|
| `name` | Text, optional | Name im Menü; fehlt er, gilt der Dateiname ohne Endung |
| `schrift` | `"ubuntu"`, `"inter"` oder `"jetbrains_mono"` | Schrift für Zeit und Phasenwort (Abschnitt 2.3) |
| `fokus` | Farbe | Akzentfarbe Fokusphase |
| `kurze_pause` | Farbe | Akzentfarbe kurze Pause |
| `lange_pause` | Farbe | Akzentfarbe lange Pause |
| `hintergrund` | Farbe mit Deckkraft | Fläche des Overlays |
| `vordergrund` | Farbe | Zeit, volle Zyklus-Punkte, Symbole |
| `gedaempft` | Farbe | leere Zyklus-Punkte, Spur des Balkens |
| `bild` | Pfad, optional | Hintergrundbild JPG oder PNG, relativ zur Theme-Datei |
| `tray_zeichen` | Text, optional | ein Unicode-Zeichen statt des Kreises im Tray |

- Farben als `"#RRGGBB"` oder `"#RRGGBBAA"`. Die Deckkraft von `hintergrund` steht im Alphakanal (`"#1E1E1ED9"` = 85 %). Bei den anderen Farben wird ein Alphakanal ignoriert (immer deckend).
- Die Akzentfarbe gilt für Phasenwort, Füllung des Balkens, Ring um den aktuellen Zyklus-Punkt, Aufblinken und Tray-Icon.
- Layout und Größe gehören **nicht** zum Theme. Die Schrift ist nur aus den drei eingebauten wählbar, beliebige Schriftdateien gibt es nicht.

### 7.2 Eingebaute Themes

Eingebettet, nicht änderbar, ohne Bild, mit Kreis im Tray. *(ab v1.1.0)* Im Theme-Editor lassen sie sich als eigenes Theme kopieren (Abschnitt 7.7). *Dunkel* ist die Voreinstellung. Die App folgt **nicht** dem Hell-/Dunkelmodus von Windows.

| Feld | Dunkel | Hell |
|---|---|---|
| `hintergrund` | `#1E1E1ED9` (85 %) | `#F5F5F5E6` (90 %) |
| `vordergrund` | `#F0F0F0` | `#202020` |
| `gedaempft` | `#5A5A5A` | `#B0B0B0` |
| `fokus` | `#E5534B` | `#C62828` |
| `kurze_pause` | `#4CAF50` | `#2E7D32` |
| `lange_pause` | `#42A5F5` | `#1565C0` |
| `schrift` | `ubuntu` | `ubuntu` |

### 7.3 Eigene Themes

- Je eine TOML-Datei `*.toml` im **Theme-Ordner** `%USERPROFILE%\.rusty_pomodoro_overlay\themes\`.
- Fehlende Felder **erben von *Dunkel***. Ein ungültiges oder unbekanntes Feld wird ignoriert, dann gilt der Wert aus *Dunkel*.
- Gespeichert wird ein Theme über seinen **Schlüssel**: `dunkel` und `hell` für die eingebauten, sonst der Dateiname ohne Endung (`tomate` für `tomate.toml`). Die Schlüssel `dunkel` und `hell` sind reserviert. Eine eigene Datei mit diesem Namen erscheint ausgegraut mit dem Zusatz `(Name reserviert)`.
- *(ab v1.1.0)* Eigene Themes lassen sich im Theme-Editor ändern (Abschnitt 7.7) oder weiter von Hand im Editor. Gelöscht wird nur im Explorer.
- Beispiel: das *Beispiel-Theme* `tomate.toml` (bis v1.1.1 stand hier ein Beispiel `pipboy.toml`; es entfällt, weil es eine fremde Marke nachahmt):

  ```toml
  # Beispiel-Theme „Tomate“ – Rusty Pomodoro Overlay
  # Diese Datei ist ein gewöhnliches eigenes Theme: Du kannst sie hier oder im
  # Einstellungsfenster (Aussehen) ändern. Fehlt ein Feld, gilt der Wert aus „Dunkel“.
  # Farben als "#RRGGBB"; nur beim Hintergrund zählt "#RRGGBBAA" (AA = Deckkraft).

  # Name im Menü Theme ▸
  name = "Tomate"

  # Schrift für Zeit und Phasenwort: "ubuntu", "inter" oder "jetbrains_mono"
  schrift = "jetbrains_mono"

  # Akzentfarben je Phase (Phasenwort, Balken, Ring, Aufblinken, Tray-Icon)
  fokus = "#F2553A"        # tomatenrot
  kurze_pause = "#8BD45B"  # blattgrün
  lange_pause = "#E8C547"  # sonnengelb

  # Fläche des Overlays: dunkles Blattgrün, 85 % deckend (gilt auch für das Bild)
  hintergrund = "#13221AD9"

  # Zeit, volle Zyklus-Punkte, Symbole
  vordergrund = "#EAF5E4"

  # leere Zyklus-Punkte, Spur des Balkens
  gedaempft = "#3F5A47"

  # Hintergrundbild (JPG oder PNG) neben dieser Datei: Ranken mit Blättern
  bild = "tomate.png"

  # Ein Zeichen im Tray statt des Kreises, einfarbig in der Akzentfarbe
  tray_zeichen = "🍅"
  ```

  Maßgeblich ist die Datei [`assets/tomate.toml`](assets/tomate.toml). Das Bild [`assets/tomate.png`](assets/tomate.png) zeigt Ranken mit Blättern in zwei etwas helleren Grüntönen auf `#13221A`, 480 × 240 px, RGB ohne Alpha, 13 572 Byte; der Kontrast ist bewusst gering, damit die Ziffern lesbar bleiben. Gewählt im [Prototyp](https://github.com/ckroeger/rusty-pomodoro-overlay/tree/prototype/12-aussehen-tomate) (Entwurf „Beet“).

#### Beispiel-Theme *(ab v1.2.0)*

- *Tomate* ist ein **gewöhnliches eigenes Theme**, kein drittes eingebautes: `tomate.toml` und `tomate.png` sind eingebettet (Abschnitt 2.3) und werden als Dateien geschrieben.
- **Wann:** nur, wenn beim Start der Theme-Ordner **fehlt** (Abschnitt 10.1). Dann legt die App den Ordner an, schreibt zuerst `tomate.png`, dann `tomate.toml` atomar über `tomate.toml.tmp`. Fehler dabei werden still übergangen, es gibt keinen zweiten Versuch und keine Fehlerzeile.
- Legt *Theme-Ordner öffnen* oder *Anlegen* im Theme-Editor den Ordner während des Laufs an, kommt *Tomate* nicht dazu.
- Aktiv bleibt *Dunkel*. *Tomate* steht nur zur Auswahl (Menü *Theme ▸*, *Aussehen*).
- Danach gehört die Datei dem Nutzer: im Theme-Editor änderbar, eine gelöschte Datei bleibt weg (der Ordner existiert ja). Ein gelöschter Ordner bringt sie beim nächsten Start zurück. Kein Menüpunkt zum Nachholen.

### 7.4 Menü *Theme ▸*

```
[✓] Dunkel
[ ] Hell
─────────
[ ] <eigene Themes, alphabetisch nach Name>
─────────
Theme-Ordner öffnen
```

- Das aktive Theme hat ein Häkchen. Ein Klick wechselt **sofort** und speichert die Wahl. Ein Klick auf das aktive Theme lädt es neu.
- Der Ordner wird **im Sekundentakt** neu gelesen, kein Datei-Watcher: nur Dateinamen und Änderungszeitpunkte; neu geparst wird nur, was sich geändert hat. Das Untermenü ist beim Öffnen also höchstens 1 s alt. (Direkt beim Öffnen lesen geht beim Tray-Menü nicht: `tray-icon` öffnet es selbst, und solange es offen ist, steht die Event-Loop.)
- *Theme-Ordner öffnen* legt den Ordner an, falls er fehlt, und öffnet ihn im Explorer (`ShellExecuteW` mit `explore`).
- Fehler stehen nur als Zusatz im Menütext:
  - Datei nicht lesbar (Syntaxfehler): Eintrag ausgegraut, z. B. `tomate (Fehler in Zeile 4)`. Als Name dient dann der Dateiname.
  - Bild fehlt oder lässt sich nicht dekodieren: Theme bleibt wählbar, verwendet die Farbe `hintergrund`, Menütext z. B. `Tomate (Bild fehlt)`.
- Ist das gespeicherte aktive Theme beim Start oder nach einer Änderung weg oder kaputt, verwendet die App *Dunkel*. Der gespeicherte Schlüssel bleibt erhalten und gilt wieder, sobald die Datei repariert ist.

### 7.5 Hintergrundbild

- Es **ersetzt** die Füllfarbe von `hintergrund`. Die **Deckkraft von `hintergrund` gilt für das Bild**, bei PNG wird der Alphakanal damit multipliziert.
- Es **füllt** das Overlay: proportional skaliert, bis die Fläche ganz bedeckt ist, und **mittig beschnitten** (über das UV-Rechteck). Keine Verzerrung, die Form des Overlays bleibt.
- Dekodieren in einem **kurzen Hintergrund-Thread** (dem einzigen eigenen Thread der App): `ImageReader::open` → `with_guessed_format` → `into_decoder` → `orientation` → `DynamicImage::from_decoder` → `apply_orientation` → bei Bedarf `thumbnail_exact` → `into_rgba8`. Ergebnis per Kanal an die UI, dann `request_repaint()`. Bis dahin gilt die Farbe `hintergrund`. Jeder Fehler wird zu `(Bild fehlt)`.
- **Verkleinern ist Pflicht:** Ziel ist die Fläche des Overlays bei 300 % × DPI-Faktor des aktuellen Monitors. Größere Bilder werden verkleinert, nie vergrößert. Sonst bricht `egui_glow` bei zu großen Texturen ab.
- Textur mit `ColorImage::from_rgba_unmultiplied` und `TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..TextureOptions::LINEAR }`. Gezeichnet mit dem Farbton `Color32::from_white_alpha(deckkraft)`.

### 7.6 Tray-Icon

- Größe `GetSystemMetricsForDpi(SM_CXSMICON, dpi)` (16/20/24/32 px), RGBA nicht vormultipliziert (`Icon::from_rgba`).
- **Ohne Tray-Zeichen:** gefüllter Kreis in der Akzentfarbe der aktuellen Phase, mit 1 px Rand Abstand.
- **Mit Tray-Zeichen:** ein Zeichen für alle Phasen, **einfarbig** in der Akzentfarbe gezeichnet. Die Kontur kommt aus *Segoe UI Symbol*, sonst aus *Segoe UI Emoji* (`%WINDIR%\Fonts\seguisym.ttf`, `seguiemj.ttf`, zur Laufzeit gelesen, nicht eingebettet) und wird mit `skrifa` + `vello_cpu` gerastert, auf ihren Umriss eingepasst und zentriert. Farbige Emoji werden einfarbig (nur `glyf`, `COLR`/`CPAL` werden nicht beachtet).
- Ein Zeichen ist **ein** Unicode-Skalar. Variantenselektoren U+FE0E/U+FE0F am Ende werden abgeschnitten. **Nicht darstellbar** (Rückfall auf den Kreis): leeres Feld, mehr als ein Skalar (ZWJ-Folgen, Hautfarben, Flaggen, Tastenkappen), keine der beiden `cmap` kennt das Zeichen, oder die Kontur ist leer.
- Gedimmt bei *angehalten* und *bereit* (wie im Overlay, Mischung zu `hintergrund`).
- Gerastert wird einmal pro Theme und Größe als Maske, danach nur umgefärbt. Das Icon wird nur bei Änderung von Phase, gedimmt oder Theme neu gesetzt.

### 7.7 Theme-Editor *(ab v1.1.0)*

Der Abschnitt *Aussehen* im Einstellungsfenster (Abschnitt 8.5) ist ein vollständiger Editor für **alle Felder** des aktiven Themes:

```
Aussehen
  Theme  [ Tomate ▾ ]  [Als eigenes Theme kopieren]
    Name [ Tomate Kopie ]  [Anlegen]  [Abbrechen]       (nur beim Kopieren)
    ⚠ Name schon vergeben                               (nur beim Kopieren, wenn so)
  Eingebautes Theme – nicht änderbar                    (nur bei Dunkel und Hell)
  Name          [ Tomate                ]
  Schrift       [ JetBrains Mono ▾ ]
  Fokus         [■] #F2553A
  Kurze Pause   [■] #8BD45B
  Lange Pause   [■] #E8C547
  Hintergrund   [■] #13221A
  Deckkraft     [━━━━━━━━━━━━━━○───] 85 %
  Vordergrund   [■] #EAF5E4
  Gedämpft      [■] #3F5A47
  Bild          [Bild wählen …]  tomate.png  [✕]
  Tray-Zeichen  [ 🍅 ]  [✕]
  ⚠ <Schreib- oder Kopierfehler>                        (nur bei Fehlern)
  Anleitung: eigenes Theme erstellen                    (ab v1.5.0, Abschnitt 8.5)
```

**Anzeige**
- Jedes Feld zeigt immer den **wirksamen** Wert, auch geerbte (von *Dunkel*) ohne Kennzeichnung. Ein „zurück auf erben“ gibt es nicht.
- Ein ungültiger Wert in der Datei bekommt neben dem Feld ⚠ mit Grund, z. B. `fokus: "#GGG" ist keine Farbe`. Angezeigt wird der wirksame Wert (aus *Dunkel*); eine Änderung ersetzt den ungültigen Wert in der Datei.

**Bedienelemente**
- **Farben** (`fokus`, `kurze_pause`, `lange_pause`, `hintergrund`, `vordergrund`, `gedaempft`): egui-Farbknopf `color_edit_button_srgb` (deckend, ohne Alpha) mit dem Hex-Wert `#RRGGBB` als Text daneben.
- **Deckkraft:** eigener Regler 0–100 % in 1-%-Schritten, er schreibt den Alphakanal von `hintergrund`. Geschrieben wird `hintergrund` immer als `"#RRGGBBAA"`, die anderen Farben als `"#RRGGBB"`, Hex in Großbuchstaben. Prozent → Alpha: `round(p × 255 / 100)`, angezeigt `round(a × 100 / 255)`.
- **Schrift:** Auswahlliste „Ubuntu“ / „Inter“ / „JetBrains Mono“ (`ubuntu`, `inter`, `jetbrains_mono`).
- **Name:** Textfeld. Datei und Schlüssel bleiben beim Umbenennen gleich. Ist der Name leer oder (ohne Beachtung der Groß-/Kleinschreibung) schon an ein anderes Theme vergeben, auch an *Dunkel* oder *Hell*, steht darunter ⚠ „Name schon vergeben“ bzw. „Name fehlt“, und der Wert wird weder angewendet noch gespeichert. Beim Schließen des Fensters wird ein solcher Wert verworfen.
- **Bild:** `[Bild wählen …]  <dateiname>  [✕]`.
  - *Bild wählen …* öffnet den Windows-Dialog „Öffnen“ (`GetOpenFileNameW`) mit dem Filter `Bilder (*.jpg;*.jpeg;*.png)`. Solange er offen ist, steht die Event-Loop (wie beim Tray-Menü).
  - Das gewählte Bild wird in den Theme-Ordner kopiert, außer es liegt schon dort. Liegt dort schon eine Datei gleichen Namens mit **gleichem** Inhalt, wird sie genommen; mit **anderem** Inhalt wird hochgezählt (`foto.jpg` → `foto-2.jpg` → `foto-3.jpg`). `bild` bekommt den Dateinamen (relativ zur Theme-Datei).
  - ✕ entfernt nur das Feld `bild`, die Bilddatei bleibt liegen.
  - Fehlt das Bild oder lässt es sich nicht dekodieren, steht statt des Dateinamens `(Bild fehlt)`.
- **Tray-Zeichen:** kurzes Textfeld. Ist das Zeichen nicht darstellbar (Abschnitt 7.6), steht daneben ⚠ „nicht darstellbar, Kreis wird verwendet“; gespeichert wird es trotzdem. Ein leeres Feld oder ✕ entfernt das Feld `tray_zeichen`. Keine Vorschau, keine Zeichenauswahl (die Emoji-Leiste von Windows, Win + ., funktioniert im Feld).
- Die Breite des Fensters bleibt fest, die Höhe richtet sich nach dem Inhalt.

**Eingebaute Themes**
- *Dunkel* und *Hell* bleiben unveränderlich. Ist eins aktiv, sind alle Felder unterhalb der Theme-Auswahl ausgegraut, darüber steht „Eingebautes Theme – nicht änderbar“. Es gibt keine automatische Kopie bei der ersten Änderung und keine Überlagerung in der Einstellungsdatei.
- Ist das gespeicherte aktive Theme kaputt oder weg, gilt *Dunkel* (Abschnitt 7.4), also ist auch der Editor gesperrt. In eine kaputte Datei schreibt die App nie.

**Als eigenes Theme kopieren** (für jedes Theme, eingebaut oder eigen)
1. Ein Klick zeigt die Zeile `Name [ <Name> Kopie ] [Anlegen] [Abbrechen]`, vorbelegt mit dem Namen des aktiven Themes und „ Kopie“.
2. Der **Schlüssel** (Dateiname ohne `.toml`) wird aus dem Namen abgeleitet: Kleinbuchstaben; `ä`→`ae`, `ö`→`oe`, `ü`→`ue`, `ß`→`ss`; jedes andere Zeichen außer `a–z` und `0–9` → `-`; mehrere `-` werden zu einem; `-` am Anfang und Ende fallen weg; bleibt nichts übrig, `theme`. Beispiel: „Meine Tomate!“ → `meine-tomate`.
3. *Anlegen* ist gesperrt, mit dem Hinweis „Name schon vergeben“ darunter, wenn der Name leer ist, wenn ein anderes Theme (ohne Beachtung der Groß-/Kleinschreibung) schon so heißt oder wenn der Schlüssel schon vergeben ist (Datei vorhanden, auch kaputt, oder `dunkel`/`hell`).
4. *Anlegen* legt bei Bedarf den Theme-Ordner an, schreibt `<schlüssel>.toml` atomar über `<schlüssel>.toml.tmp`, macht das neue Theme zum aktiven (gespeichert in der Einstellungsdatei) und gibt den Editor frei. *Abbrechen* oder `Esc` blendet die Zeile aus.
5. **Inhalt der Kopie:**
   - Von einem **eingebauten** Theme: eine vollständige Datei mit allen Feldern, gleich aufgebaut und kommentiert wie `tomate.toml` (Abschnitt 7.3), Kopfzeile `# Theme „<Name>“ – Rusty Pomodoro Overlay`, die Werte des eingebauten Themes, `bild` und `tray_zeichen` auskommentiert (`# bild = "bild.jpg"`, `# tray_zeichen = "★"`).
   - Von einem **eigenen** Theme: der Dateitext unverändert, nur `name` wird mit `toml_edit` ersetzt (oder ergänzt, falls er fehlt). Das Bild wird **nicht** kopiert, der relative Pfad zeigt weiter auf dieselbe Datei im Theme-Ordner.

**Schreiben**
- Jede Änderung gilt **sofort im Speicher** (das Overlay zeigt sie gleich).
- Geschrieben wird für **alle** Felder erst nach **1 s ohne weitere Änderung** am Theme, sofort beim Schließen des Fensters, vor einem Theme-Wechsel, beim *Beenden* und bei `WM_ENDSESSION` (wie die Einstellungsdatei, Abschnitt 10.4).
- Mit `toml_edit` wie bei der Einstellungsdatei (Abschnitt 8.3): vorher frisch einlesen, Kommentare, Reihenfolge und Formatierung bleiben, nur geänderte Werte werden ersetzt, neue am Ende ergänzt, entfernte (Bild, Tray-Zeichen) gelöscht. **Atomar** über `<schlüssel>.toml.tmp` und `std::fs::rename`.
- Ist die Datei beim Schreiben inzwischen kaputt (Syntaxfehler), schreibt die App nicht, der Wert gilt bis dahin nur im Speicher. Das Einlesen im Sekundentakt (Abschnitt 7.4) erkennt die kaputte Datei, das aktive Theme fällt auf *Dunkel* zurück.
- Eigene Schreibvorgänge lösen kein erneutes Einlesen aus (die App merkt sich den Änderungszeitpunkt nach dem eigenen Schreiben, wie in 8.4).
- Ändert jemand die Datei von Hand, während das Fenster offen ist, gewinnt der Stand aus der Datei, sobald sie im Sekundentakt neu gelesen wird; noch nicht geschriebene Änderungen aus dem Editor werden dann verworfen.
- Schreib- und Kopierfehler erscheinen als ⚠-Zeile am Ende von *Aussehen*, z. B. `⚠ Theme konnte nicht gespeichert werden` oder `⚠ Bild konnte nicht kopiert werden`. Sie verschwinden beim nächsten erfolgreichen Schreiben bzw. Kopieren. Sie stehen nicht im Menü.

**Nicht vorgesehen:** Themes löschen (im Explorer, dann greift die Rückfall-Regel aus 7.4), die einheitliche Deckkraft des ganzen Fensters (`LWA_ALPHA`; falls später nötig, als Einstellung, nicht als Theme-Feld).

---

## 8. Einstellungen

### 8.1 Ort

```
%USERPROFILE%\.rusty_pomodoro_overlay\
├── einstellungen.toml
├── absturz.txt          (nur nach einem Absturz)
└── themes\
    ├── tomate.toml       (Beispiel-Theme, ab v1.2.0)
    └── tomate.png
```

Kein `%APPDATA%`, kein portabler Modus.

### 8.2 Die Datei

Beim ersten Start legt die App Ordner und Datei an, als Kopie von `assets/einstellungen.toml`:

```toml
# Rusty Pomodoro Overlay – Einstellungen
# Die App liest diese Datei jede Sekunde neu, wenn sie sich geändert hat.
# Ungültige Werte ersetzt sie durch die Voreinstellung und meldet das im Menü.
# Wer ganz neu anfangen will, löscht diese Datei.

# Dauer der Phasen in ganzen Minuten (1 bis 180)
fokus_minuten = 25
kurze_pause_minuten = 5
lange_pause_minuten = 15

# Fokusphasen pro Zyklus (1 bis 12); danach kommt die lange Pause
fokusphasen_pro_zyklus = 4

# Nächste Phase automatisch starten (true) oder bereit stellen (false)
pause_automatisch_starten = true
fokus_automatisch_starten = false

# Hinweis, wenn eine Phase abläuft
ton = true
signal_im_overlay = true
overlay_bei_phasenwechsel_einblenden = false

# Theme: "dunkel", "hell" oder der Dateiname (ohne .toml) im Ordner themes
theme = "dunkel"

# Overlay
immer_im_vordergrund = true
overlay_anzeigen = true
# Größe in Prozent (50 bis 300)
skalierung = 100
# Obere linke Ecke in Bildschirmpixeln; fehlt der Wert, erscheint das Overlay unten rechts
# position = [1600, 900]
```

- Typen: Zahlen als TOML-Integer, Schalter als Boolean, `theme` als String, `position` als Array aus zwei Integern.
- *Click-through* steht **nicht** in der Datei (beim Start immer aus). *Mit Windows starten* steht **nicht** in der Datei (maßgeblich ist der Registry-Eintrag, Abschnitt 10.3).
- Ungültiger Wert (falscher Typ, außerhalb des Bereichs): Voreinstellung verwenden, melden. Jeder Wert wird **einzeln** geprüft. Unbekannter Schlüssel: ignorieren, melden. Fehlender Schlüssel: Voreinstellung, **nicht** melden.

### 8.3 Schreiben

- Mit `toml_edit`: Kommentare, Reihenfolge und Formatierung bleiben, nur der geänderte Wert wird ersetzt bzw. am Ende ergänzt.
- Vor jedem Schreiben liest die App die Datei frisch ein und ändert nur ihre Werte.
- **Atomar:** in `einstellungen.toml.tmp` schreiben, dann über die alte Datei umbenennen (`std::fs::rename`).
- **Position und Skalierung** werden erst nach 1 s ohne weitere Änderung geschrieben, alles andere sofort.
- Bei einem Syntaxfehler in der Datei schreibt die App **nicht**, bis die Datei wieder lesbar ist. Änderungen aus Menü und Maus gelten bis dahin nur im Speicher.

### 8.4 Hand-Änderungen

- Im Sekundentakt prüft die App den **Änderungszeitpunkt** der Datei und liest sie bei Änderung neu (kein Datei-Watcher). Eigene Schreibvorgänge lösen kein erneutes Einlesen aus (die App merkt sich den Zeitpunkt nach dem eigenen Schreiben).
- Speichert ein Editor, gewinnt der Stand aus dem Editor.
- Was gilt wann: Dauern und Zyklus nach Abschnitt 3.5, alles andere sofort.
- Wird die Datei gelöscht, legt die App sie beim nächsten Takt neu an (Vorlage) und übernimmt die Voreinstellungen.

### 8.5 Einstellungsfenster

- Geöffnet über **Einstellungen …**. Ist es schon offen, wird es nach vorn geholt (`ViewportCommand::Focus`). Höchstens eins.
- Ein **immediate Viewport** (`show_viewport_immediate`) nur, solange es offen ist. Ein normales Fenster mit Titelleiste „Rusty Pomodoro Overlay – Einstellungen“, Taskleisten-Schaltfläche und Fokus. Feste Größe (*ab v1.1.0* feste Breite, die Höhe richtet sich nach dem Inhalt), öffnet in der Bildschirmmitte, Position wird nicht gespeichert. Standard-Aussehen von egui, folgt nicht dem Overlay-Theme. *(ab v1.3.1)* Titelleiste, Taskleiste und Alt+Tab zeigen das App-Icon (Abschnitt 2.4).
- Ist das Overlay *ausgeblendet*, sendet die App an den Haupt-Viewport `ViewportCommand::RequestPaintWhileHidden`, solange das Fenster offen ist, damit das Fenster gezeichnet wird.
- Geschlossen mit ✕, `Esc` oder Alt+F4.
- Jede Änderung **gilt und speichert sofort**, kein *OK*/*Abbrechen*, kein eigener Zwischenstand: Das Formular liest bei jedem Zeichnen den aktuellen Stand und schickt jede Änderung sofort an die Einstellungsdatei. *(ab v1.1.0)* Ausnahme: Änderungen am Theme gelten sofort, geschrieben werden sie nach der 1-s-Regel aus 7.7.
- Inhalt von oben nach unten:

  ```
  ┌ ⚠ <alle Fehler der Einstellungsdatei, eine Zeile je Fehler>   (nur bei Fehlern)
  Ablauf
    Fokusphase            [ 25 ] min     (DragValue 1–180)
    Kurze Pause           [  5 ] min
    Lange Pause           [ 15 ] min
    Fokusphasen pro Zyklus [ 4 ]         (DragValue 1–12)
    [✓] Pause automatisch starten
    [ ] Fokus automatisch starten
  Hinweis
    [✓] Ton
    [✓] Signal im Overlay
    [ ] Overlay bei Phasenwechsel einblenden
  Aussehen
    Theme  [ Dunkel ▾ ]                  (dieselbe Liste wie im Menü, ohne kaputte)
    …                                    (ab v1.1.0: Theme-Editor, Abschnitt 7.7)
  System
    [ ] Mit Windows starten
  ─────────
  [Datei öffnen]  [Theme-Ordner öffnen]
  Grafik: <GL_RENDERER> · Version <CARGO_PKG_VERSION> · Projektseite   (Link ab v1.5.0)
  ```

- *(ab v1.5.0)* **Links zur Projektseite** (Abschnitt 14.5), geöffnet im Standardbrowser (`ShellExecuteW` mit `open` auf die URL), beide auf die deutschen Seiten:
  - „Anleitung: eigenes Theme erstellen“ am Ende des Theme-Editors → `https://ckroeger.github.io/rusty-pomodoro-overlay/de/themes/tutorial/`
  - „Projektseite“ hinter der Versionsanzeige → `https://ckroeger.github.io/rusty-pomodoro-overlay/de/`
  - Als egui-`Hyperlink`-artige Beschriftung (`ui.link`). Kein neuer Menüpunkt.
- *Datei öffnen* öffnet `einstellungen.toml` mit dem Standardprogramm (`ShellExecuteW` mit `open`). Gibt es keins (Rückgabe ≤ 32), mit `notepad.exe`.
- **Grafik:** `GL_RENDERER` wird einmal beim Start über `frame.gl()` gelesen. So lässt sich prüfen, ob die iGPU läuft (Abschnitt 12).

---

## 9. Fehler sichtbar machen

- **Keine Dialoge** im Normalbetrieb, kein Logging-Crate, keine Logdatei.
- **Einstellungsdatei:** Solange ein Fehler besteht, steht ganz oben im Menü eine Zeile, ein Klick darauf öffnet die Datei:
  - `⚠ Einstellungen: Fehler in Zeile 4` (Syntaxfehler; die zuletzt gültigen Werte bleiben)
  - `⚠ Einstellungen: fokus_minuten = 500 ungültig, 25 verwendet`
  - `⚠ Einstellungen: unbekannter Schlüssel farbe`
  - bei mehreren Fehlern der erste mit dem Zusatz `(+2 weitere)`.
- **Sonstige Laufzeitfehler** erscheinen als eigene Zeile oben im Menü, ein Klick blendet sie aus:
  - `⚠ Autostart: Eintrag konnte nicht gesetzt werden`
  - `⚠ Einstellungen: Datei konnte nicht geschrieben werden`
- Theme-Fehler stehen nur im Untermenü *Theme ▸* (Abschnitt 7.4). *(ab v1.1.0)* Ungültige Werte, Schreib- und Kopierfehler des Theme-Editors stehen nur im Abschnitt *Aussehen* des Einstellungsfensters (Abschnitt 7.7). Fehler beim Anlegen des Beispiel-Themes werden still übergangen (Abschnitt 7.3). Ein fehlendes Audiogerät ist kein Fehler (Rückgabewert von `PlaySoundW` wird ignoriert).
- Tray-Tooltip: zweite Zeile `⚠ Fehler in den Einstellungen`, solange irgendeine Fehlerzeile besteht. Das Overlay zeigt keine Fehler.
- **Absturz:** Ein Panic-Hook (gesetzt als Erstes in `main`) schreibt Meldung und Ort nach `%USERPROFILE%\.rusty_pomodoro_overlay\absturz.txt` (überschreibend) und zeigt `MessageBoxW` mit Text und Pfad. Gibt `eframe::run_native` `Err` zurück, zeigt die App dieselbe MessageBox mit dem Fehlertext.

---

## 10. Lebenszyklus

### 10.1 Start

1. Panic-Hook setzen.
2. Mutex `Local\rusty_pomodoro_overlay` anlegen. Existiert er schon: Event `Local\rusty_pomodoro_overlay_zeigen` öffnen, setzen, still beenden (Exit-Code 0).
3. Sonst Event `Local\rusty_pomodoro_overlay_zeigen` anlegen (Auto-Reset).
4. Einstellungsdatei öffnen (bei Bedarf anlegen). *(ab v1.2.0)* Fehlt der Theme-Ordner, ihn anlegen und das Beispiel-Theme hineinschreiben (Abschnitt 7.3). Theme laden.
5. `eframe::run_native` mit unsichtbarem Overlay. Im ersten `logic`-Aufruf: HWND holen, Fensterstile setzen, Tray-Icon und Menü bauen, Position setzen, Overlay ohne Fokus zeigen (wenn *Overlay anzeigen* an ist).

Fokusphase 1 ist *bereit*. Ein Autostart verhält sich wie jeder andere Start.

### 10.2 Zweiter Start

Ein `cargo run` neben einer installierten Instanz zählt ebenso als zweiter Start. Die laufende Instanz fragt das Event im Sekundentakt mit `WaitForSingleObject(event, 0)` ab. Ist es gesetzt: Overlay einblenden (ohne Fokus, *Overlay anzeigen* = an, gespeichert), über alle normalen Fenster holen (`SetWindowPos` mit `HWND_TOPMOST` und, ohne *Immer im Vordergrund*, gleich danach `HWND_NOTOPMOST`, beides mit `SWP_NOACTIVATE`) und einmal aufblinken lassen (wie 6.2 Punkt 2, in der aktuellen Akzentfarbe, auch wenn *Signal im Overlay* aus ist). Kein Ton, kein *Hinweis*.

### 10.3 Autostart

- Schalter *Mit Windows starten* nur im Einstellungsfenster, Voreinstellung aus.
- Wert `RustyPomodoroOverlay` unter `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` mit dem Pfad der **laufenden Exe** in Anführungszeichen. Anschalten legt den Wert an, Ausschalten löscht ihn. Der Schalter zeigt, ob der Wert existiert.
- Die App korrigiert einen veralteten Pfad nicht selbst (z. B. wenn er aus `cargo run` heraus auf `target\…` gesetzt wurde). Das README weist darauf hin (ab v1.5.0 die Projektseite).
- *(ab v1.4.0)* Der Installer kann denselben Wert setzen (Aufgabe „Mit Windows starten“), und der Deinstaller entfernt ihn immer (Abschnitt 14.4). Wer zwei Exen hat (installiert und aus `cargo install`), bekommt keine Sonderbehandlung: Der Mutex lässt nur eine laufen, der Autostart zeigt auf die Exe, aus der er zuletzt gesetzt wurde.

### 10.4 Beenden

- Nur über **Beenden** im Menü, sofort, ohne Rückfrage, auch wenn eine Phase läuft: `beenden`-Flag setzen, ausstehende Einstellungen schreiben (`sichern()`), *(ab v1.1.0)* ausstehende Theme-Änderungen schreiben, `ViewportCommand::Close`.
- Alt+F4 auf dem Overlay wird verworfen (Abschnitt 5.1).
- **Herunterfahren und Abmelden:** `plattform` hängt sich mit `SetWindowSubclass` an das Overlay-HWND und ruft bei `WM_ENDSESSION` (`wParam` = TRUE) synchron die Sicherung der Einstellungsdatei auf. Dafür hält `einstellungsdatei` ausstehende Änderungen hinter `Arc<Mutex<…>>` und gibt einen klonbaren Griff `Sicherung` heraus, dessen `sichern()` aus der Fensterprozedur aufgerufen werden darf. *(ab v1.1.0)* Dasselbe gilt für ausstehende Theme-Änderungen: `themeordner` gibt nach demselben Muster einen eigenen klonbaren Griff heraus, die Fensterprozedur ruft beide auf. Windows wird nicht aufgehalten.
- Beim normalen Beenden wird das `TrayIcon` gedroppt (Icon verschwindet) und der Mutex freigegeben. Nach einem Absturz bleibt ein totes Tray-Icon stehen, bis man mit der Maus darüberfährt. Das nehmen wir hin.

---

## 11. Architektur

### 11.1 Dateien

```
src/
├── main.rs               windows_subsystem, Panic-Hook, Mutex/Event, run_native
├── app.rs                Schale: App, logic, ausfuehren
├── ablauf.rs             rein
├── hinweis.rs            rein
├── anzeige.rs            rein
├── menue.rs              rein
├── theme.rs              rein
├── einstellungsdatei.rs  Ein- und Ausgabe
├── themeordner.rs        Ein- und Ausgabe: Theme-Ordner im Sekundentakt lesen,
│                         ab v1.1.0 Themes schreiben, kopieren, Bild übernehmen,
│                         ab v1.2.0 Beispiel-Theme anlegen
├── grafik.rs             Bild dekodieren, Tray-Icon rastern
├── tray.rs               Adapter für tray-icon/muda
├── schriften.rs          eingebettete Schriften, FontDefinitions
├── plattform.rs          windows-sys, freie Funktionen
├── overlay.rs            egui: zeichnet Anzeige, übersetzt Eingaben
└── einstellungsfenster.rs egui: zweiter Viewport, ab v1.1.0 mit Theme-Editor
build.rs                  ab v1.3.1: App-Icon und VERSIONINFO (winresource)
assets/                   WAVs, Schriften, Vorlage einstellungen.toml,
                          ab v1.2.0 tomate.toml/.png, ab v1.3.1 app-icon.ico/-256.png
examples/klaenge_erzeugen.rs
examples/app_icon_erzeugen.rs        ab v1.3.1
tests/zeilenenden.rs
.github/workflows/build.yml          ab v1.3.0 (Abschnitt 14)
.github/workflows/seite.yml          ab v1.5.0
installer/rusty-pomodoro-overlay.iss ab v1.4.0
site/                                ab v1.5.0: Astro Starlight
```

„Rein“ heißt: keine Abhängigkeit von egui, `tray-icon`/`muda`, `windows-sys` oder dem Dateisystem, keine Seiteneffekte, Zeit nur als Parameter.

### 11.2 `ablauf` (reiner Kern)

Keine Uhr als Objekt: Jeder Aufruf bekommt `jetzt: Instant`.

```rust
pub enum Phase { Fokus, KurzePause, LangePause }
pub enum Befehl { Primaeraktion, Ueberspringen, PhaseZuruecksetzen, NeuBeginnen }
pub enum Ereignis { PhaseAbgelaufen { von: Phase, nach: Phase } }

pub struct Ablaufeinstellungen {
    pub fokus: Duration, pub kurze_pause: Duration, pub lange_pause: Duration,
    pub fokusphasen_pro_zyklus: u8,
    pub pause_automatisch: bool, pub fokus_automatisch: bool,
}

pub enum Zustand { Laeuft, Angehalten, Bereit }

pub struct Stand {
    pub phase: Phase,
    pub zustand: Zustand,
    pub fokusphase: u8,          // 1-basiert: aktuelle bzw. zuletzt beendete Fokusphase
    pub erledigt: u8,            // erledigte Fokusphasen im Zyklus
    pub fokusphasen_im_zyklus: u8,
    pub rest: Duration,          // bei Bereit: volle Dauer
    pub ueberzeit: Option<Duration>,
    pub anteil: f32,             // 0.0..=1.0
}

impl Ablauf {
    pub fn neu(e: Ablaufeinstellungen) -> Self;
    pub fn befehl(&mut self, b: Befehl, jetzt: Instant) -> Vec<Ereignis>;
    pub fn takt(&mut self, jetzt: Instant) -> Vec<Ereignis>;   // beliebig oft aufrufbar, höchstens ein Ereignis
    pub fn stand(&self, jetzt: Instant) -> Stand;
    pub fn naechste_faelligkeit(&self, jetzt: Instant) -> Option<Instant>;
    pub fn einstellungen(&mut self, e: Ablaufeinstellungen);   // setzt die Regel aus 3.5 um
}
```

Die genaue Form der Typen darf die Umsetzung anpassen, solange die Schnittstelle schmal bleibt und Zeit nur als Parameter hereinkommt.

### 11.3 `hinweis`, `anzeige`, `theme`

- `hinweis`: `ausloesen(neue_phase, schalter, stoeren_erlaubt, jetzt) -> Hinweisaktionen { klang: Option<Klang>, einblenden: bool }` merkt sich den Beginn des Aufblinkens. `blinken_starten(jetzt)` für den zweiten Start. `aufblinken(jetzt) -> f32` (0 außerhalb) und `naechste_faelligkeit(jetzt)` (etwa alle 16 ms, solange es blinkt). `stoeren_erlaubt` fragt die Schale nur beim Ablauf einer Phase über `plattform` ab.
- `anzeige(stand, theme, aufblinken) -> Anzeige`: ein fertiger, rein darstellender Datensatz: Zeittext (`24:13`/`+01:05`), Symbol (keins/Pause/Start), Phasenwort, Farben (schon gedimmt bzw. aufgeblinkt), Hintergrund, Fortschritt `0.0..=1.0`, Zyklus-Punkte (Liste aus voll/hervorgehoben/leer), Tooltip-Text und Tray-Icon-Schlüssel (Phase, gedimmt). Das Overlay platziert nur noch.
- `theme`: `Theme { name, farben, schrift, bild, tray_zeichen }`, `lesen(&str, ordner) -> Result<(Theme, Vec<Warnung>), Fehler>` (Fehlendes von *Dunkel*), `eingebaute()`, `ordner_lesen(pfad) -> Vec<Themeeintrag>` fürs Menü.
- *(ab v1.1.0)* `theme` bekommt die reinen Nähte des Editors: `schluessel_aus_name(&str) -> String` (Regel aus 7.7), `name_pruefen(name, eigener: Option<&str>, themes) -> Option<Namensproblem>` (`Fehlt`/`Vergeben`; `Some(schlüssel)` beim Umbenennen, das eigene Theme zählt nicht; `None` beim Kopieren, dann zählt auch der abgeleitete Schlüssel), `kopie_eingebaut(&Theme, name) -> String` (vollständige kommentierte Datei), `kopie_eigen(text, name) -> Result<String, Fehler>` (nur `name` ersetzt), `feld_setzen(text, Feld, Option<Wert>) -> Result<String, Fehler>` (`toml_edit`, `None` löscht das Feld, die Kommentare darüber bleiben; ein neues Feld ersetzt eine auskommentierte Zeile `# feld = …` am Dateiende, sonst kommt es ans Ende), `deckkraft_zu_alpha`/`alpha_zu_deckkraft` und `Warnung::Ungueltig { feld, wert, erwartet }` mit `text()` fürs ⚠ (`fokus: "#GGG" ist keine Farbe`). `toml_edit` gilt dabei als rein.
- *(ab v1.1.0)* `themeordner` schreibt: `aendern(schluessel, Feld, Option<Wert>, jetzt)` (sofort im Speicher, Datei nach 1 s Ruhe), `takt(jetzt)` schreibt Fälliges, `sichern()` und `sicherung() -> Themesicherung` (klonbarer Griff wie in `einstellungsdatei`, 10.4), `schreibfehler()`, `warnungen(schluessel)`, `kopieren(quelle, name) -> Result<schluessel, Kopierfehler>` (`Vergeben`/`Fehlgeschlagen`), `bild_uebernehmen(pfad) -> io::Result<dateiname>` (Kopieren mit Hochzählen). *(ab v1.2.0)* `beispiel_anlegen()`, aufgerufen beim Start, wenn der Ordner fehlt.

### 11.4 `menue`

- `Aktion` gilt für **alle** Quellen: `Primaeraktion`, `Ueberspringen`, `PhaseZuruecksetzen`, `NeuBeginnen`, `Umschalten(Schalter)` (ImmerImVordergrund, ClickThrough, OverlayAnzeigen, Ton), `ThemeWaehlen(Schluessel)`, `ThemeOrdnerOeffnen`, `EinstellungsfensterOeffnen`, `EinstellungsdateiOeffnen`, `FehlerAusblenden(id)`, `Beenden`.
- `menue(stand, einstellungen, fehler, themes) -> Menuemodell` (Text, aktiv, angehakt je Eintrag, Fehlerzeilen oben, Theme-Untermenü) ist rein. `tray.rs` überträgt es nach jedem Event auf die `muda`-Einträge und ordnet die `MenuId`s den `Aktion`en zu.

### 11.5 `einstellungsdatei`

Tiefes Modul, die einzige Quelle der Einstellungen (auch Position und Skalierung):
- `oeffnen(ordner) -> Self` (legt Datei bei Bedarf an)
- `aktuell() -> (&Einstellungen, &[Fehler])`
- `aendern(Aenderung, jetzt)` (sofort oder verzögert schreiben, 8.3)
- `takt(jetzt) -> Option<&Einstellungen>` (Hand-Änderung erkannt → neue Werte; schreibt Fälliges)
- `sichern()` und `sicherung() -> Sicherung` (10.4)
- intern die reine Naht `lesen(&str) -> (Einstellungen, Vec<Fehler>)`.

Kein Dateisystem-Trait. Datei-Tests laufen gegen ein temporäres Verzeichnis (`std::env::temp_dir()` plus eindeutiger Unterordner).

### 11.6 Schale und Ereignisfluss

- Eine Verteilstelle `App::ausfuehren(aktion, jetzt)`. Linksklick und Leertaste ergeben `Primaeraktion`. Ziehen und `Strg`+Mausrad gehen als `Aenderung` direkt in die Einstellungsdatei.
- `tray-icon`/`muda` liefern Events über `MenuEvent::set_event_handler` / `TrayIconEvent::set_event_handler` in einen Kanal, gefolgt von `ctx.request_repaint()`. Kein eigener Thread. *(ab v1.1.1)* `MenuEvent::set_event_handler` bekommt den Closure in `Arc::new(…)` (Abschnitt 2.2).
- **`App::logic` läuft jede Sekunde, auch bei ausgeblendetem Overlay**, und muss beliebig oft aufrufbar sein. Feste Reihenfolge:
  1. Eingaben (Kanal, Overlay-Eingaben aus dem letzten `ui`) → `Aktion` → `ausfuehren`
  2. `einstellungsdatei.takt(jetzt)`; bei neuen Werten `ablauf.einstellungen(…)`, Theme, Fensterzustand anwenden
  3. `ablauf.takt(jetzt)`; für jedes `PhaseAbgelaufen`: `hinweis.ausloesen(…)`, Klang abspielen, ggf. einblenden
  4. fällige Prüfungen: Event zweiter Start, Position im Arbeitsbereich, Bild fertig dekodiert
  5. `anzeige(…)` berechnen; Tooltip, Tray-Icon (bei Änderung) und `Menuemodell` anwenden
  6. `ctx.request_repaint_after(min(alle Fälligkeiten, nächste volle Sekunde der Restzeit, 1 s))`
- `ui` zeichnet nur die zuletzt berechnete `Anzeige` (`overlay.rs`) und gegebenenfalls das Einstellungsfenster. Kein Timer-Thread, kein `SetTimer`.

### 11.7 `plattform`, `grafik`, `tray`

Freie Funktionen ohne Trait: Mutex/Event, Autostart (Registry), `stoeren_erlaubt()`, `klang_abspielen(&'static [u8])`, Fensterstile, `zeigen_ohne_fokus`, `fenster_rechteck`/`fenster_setzen`, Arbeitsbereich, Subclass für `WM_ENDSESSION`, `oeffnen(pfad)`, `MessageBoxW`; *(ab v1.1.0)* `bild_waehlen() -> Option<PathBuf>` (`GetOpenFileNameW`; Besitzer ist das Vordergrundfenster, also das Einstellungsfenster, weil dessen HWND im immediate Viewport nicht greifbar ist); *(ab v1.5.0)* `oeffnen` auch für URLs. `grafik`: `Hintergrund` (`setzen(ctx, bild, flaeche, neu_laden)`, `abholen(ctx)`, `textur()`, `fehlgeschlagen()`) und `Trayzeichner::icon(tray_zeichen, farbe, groesse) -> RGBA` mit Zwischenspeicher der Maske, *(ab v1.1.0)* `Trayzeichner::darstellbar(tray_zeichen)` fürs ⚠ im Theme-Editor. Die Farbe kommt fertig gedimmt aus `Anzeige.akzent`; das `Icon` baut die Schale. `tray`: `Tray` überträgt das `Menuemodell` (neu aufgebaut nur bei geänderter Aktionsfolge, sonst angeglichen), setzt Tooltip und Icon und liefert die angeklickten `Aktion`en.

---

## 12. Doku

Jeder Text hat **genau einen Ort**. Bis v1.4.0 ist das README die ganze Doku, ab v1.5.0 die Projektseite (Abschnitt 14.5), das README schrumpft.

### 12.1 Inhalt

Die Doku erklärt:
- Installieren, Starten, Beenden über das Menü. Bis v1.3.1 nur `cargo install --path .`. *(ab v1.4.0)* in dieser Reihenfolge: **Installer** (empfohlen), **nur die Exe** (portabel, vom Release), **`cargo install --path .`** (aus dem Quelltext). Dazu die SmartScreen-Warnung, weil nichts signiert ist („Weitere Informationen“ → „Trotzdem ausführen“), und das Prüfen des Downloads mit `SHA256SUMS.txt` (`Get-FileHash`). Deinstallieren über *Apps & Features*; der Datenordner `%USERPROFILE%\.rusty_pomodoro_overlay\` bleibt und wird bei Bedarf von Hand gelöscht.
- *(ab v1.3.1)* Bauen aus dem Quelltext braucht das **Windows SDK** (Abschnitt 2.1).
- Ort der Einstellungsdatei und des Theme-Ordners, das Beispiel-Theme aus 7.3. *(ab v1.2.0)* *Tomate* statt `pipboy.toml`, mit dem Hinweis, dass es nur kommt, wenn der Theme-Ordner beim Start fehlt. *(ab v1.1.0)* Themes über den Theme-Editor ändern und kopieren.
- **iGPU bevorzugen:** Auf Laptops mit zwei Grafikkarten ist das **nötig für die Durchsicht**: Auf der dGPU (gemessen: NVIDIA RTX A2000 mit Optimus, OpenGL) geht das Alpha pro Pixel verloren, der Hintergrund wird deckend. Das gilt auch für den Spike und ist eine Grenze von OpenGL auf Hybrid-GPUs (egui #4451), kein Fehler der App. Außerdem braucht die App auf der iGPU deutlich weniger RAM (gemessen ~94 MB statt ~168 MB). Weg: Einstellungen → System → Anzeige → Grafik → Exe hinzufügen → *Energiesparmodus*. Prüfen über die Zeile *Grafik* im Einstellungsfenster. Bis v1.3.1 greift die App dafür nicht selbst ein. *(ab v1.4.0)* Fehlt für den Pfad der Exe ein Eintrag, setzt die App selbst *Energiesparmodus* (Abschnitt 2.1); der Weg über die Einstellungen ist dann nur noch nötig, um eine Wahl zu ändern. Der Eintrag hängt am Exe-Pfad, `cargo run` bekommt einen eigenen.
- **Autostart** zeigt auf die Exe, aus der er eingeschaltet wurde. Also in der installierten Version einschalten, nicht aus `cargo run` heraus.
- **Pfade** in diesen Hinweisen: bis v1.3.1 `%USERPROFILE%\.cargo\bin\rusty-pomodoro-overlay.exe`. *(ab v1.4.0)* zuerst `%LOCALAPPDATA%\Programs\Rusty Pomodoro Overlay\rusty-pomodoro-overlay.exe` (Installer), dann der `cargo install`-Pfad.
- Grenzen: *Bitte nicht stören* von Windows 11 wird nicht erkannt, nur Vollbild und Präsentation.

### 12.2 README *(ab v1.5.0)*

Das README enthält nur noch: eine Kurzbeschreibung, den Link zur Projektseite (`https://ckroeger.github.io/rusty-pomodoro-overlay/`) und das Bauen aus dem Quelltext (Rust, Ziel `x86_64-pc-windows-msvc`, Windows SDK, `cargo install --path .`, `cargo run --example …`, Installer, Projektseite mit `npm`), dazu die Lizenzen der Schriften. Alles andere steht auf der Projektseite.

---

## 13. Tests

### 13.1 Automatisch (`cargo test`)

`#[cfg(test)]` im jeweiligen Modul, nur über dessen Schnittstelle. Zeit als `t0 + Duration`, Standby als Sprung. Keine GUI-Tests, kein Mocking von egui, kein Dateisystem-Fake.

`ablauf` (am ausführlichsten), mindestens:
- Start: Fokusphase 1 *bereit*, volle Dauer, keine Überzeit.
- Starten, Anhalten, Fortsetzen: Restzeit stimmt nach beliebigen Takten und Pausen.
- Ablauf Fokus→Pause mit Auto-Start an: kurze Pause *läuft*, ein `PhaseAbgelaufen`.
- Ablauf Pause→Fokus mit Auto-Start aus: Fokusphase *bereit*, Überzeit wächst ab dem Ablaufzeitpunkt.
- Vierte Fokusphase → lange Pause → neuer Zyklus; *n* = 1 und *n* = 12.
- Überspringen aus *läuft*, *angehalten*, *bereit*: zählt als erledigt, kein Ereignis, keine Überzeit.
- *Phase zurücksetzen* behält den Zyklus-Fortschritt und übernimmt die neue Dauer; *Neu beginnen* setzt alles zurück.
- Geänderte Dauer: laufende Phase unverändert, *bereit* sofort, nächste Phase dieses Typs neu. Geänderte Fokusphasen pro Zyklus: erst ab nächstem Zyklus, sofort am Zyklusanfang.
- Standby-Sprung über mehrere Phasen mit Auto-Start: genau ein Ereignis, Stand wie ohne Schlaf, Überzeit ab echtem Ablaufzeitpunkt.
- `takt` hundertmal mit demselben `jetzt` ändert nichts.
- `naechste_faelligkeit` fällt auf den Ablaufzeitpunkt bzw. die nächste volle Sekunde.

Weitere:
- `hinweis`: Klang je Richtung, kein Klang bei *Ton* aus oder `stoeren_erlaubt` = false, Aufblinken genau 2 s mit drei Pulsen, Einblenden nur mit Schalter.
- `anzeige`: Auf- und Abrunden (`24:59,1` → `25:00`, `00:00` genau am Ablauf, `+00:00` zu Beginn), mehr als zwei Minutenstellen, gedimmte Farben, Zyklus-Punkte aus 5.4, Tooltip-Texte aus 4.5.
- `menue`: Ausgrau-Regeln, Primäraktion-Text, Häkchen, Fehlerzeile mit `(+n weitere)`, Theme-Untermenü (Reihenfolge, reserviert, Fehlerzusätze).
- `theme::lesen`: Erben von *Dunkel*, ungültige und unbekannte Felder (auch `schrift = "comic_sans"` → `ubuntu`), Farbformate, Syntaxfehler mit Zeile.
- `einstellungsdatei`: `lesen` mit jedem Fehlerfall aus 8.2; im temporären Verzeichnis: Anlegen der Vorlage, Kommentare bleiben beim Schreiben erhalten, atomares Schreiben, verzögertes Schreiben nach 1 s, kein Schreiben bei Syntaxfehler, Hand-Änderung wird erkannt, eigene Schreibvorgänge nicht.
- `grafik`: Verkleinern auf die Zielfläche (nie vergrößern), Rückfall auf den Kreis bei U+F0000, leerem Feld und ZWJ-Folge (mit den Systemschriften), einige Pixel von Kreis und Zeichen.
- `schriften`: Ziffern und `+` gleich breit in Inter und JetBrains Mono.
- `tests/zeilenenden.rs`: keine Textdatei im Repo hat in der Arbeitskopie CRLF (`git ls-files --eol`).

Ab v1.1.0:
- `theme`: `schluessel_aus_name` („Meine Tomate!“ → `meine-tomate`, Umlaute und `ß`, mehrere und randständige `-`, nur Sonderzeichen → `theme`); `name_vergeben` ohne Beachtung der Groß-/Kleinschreibung, auch für *Dunkel*/*Hell* und über den Schlüssel; `kopie_eingebaut` ergibt eine Datei, die `lesen` ohne Warnung zum selben Theme liest, mit auskommentiertem `bild` und `tray_zeichen`; `kopie_eigen` ändert nur `name` (ersetzt oder ergänzt), Kommentare bleiben; `feld_setzen` ersetzt, ergänzt und löscht, Kommentare bleiben, `hintergrund` als `#RRGGBBAA`; Deckkraft 0/85/100 % ↔ Alpha.
- `themeordner` im temporären Verzeichnis: Schreiben erst nach 1 s Ruhe, sofort bei `sichern()`; atomar; nie in eine kaputte Datei; eigene Schreibvorgänge lösen kein Neueinlesen aus; `kopieren` legt den Ordner an und verweigert einen vergebenen Schlüssel; `bild_uebernehmen` mit Datei schon im Ordner, gleicher Name gleicher Inhalt, gleicher Name anderer Inhalt (`-2`, `-3`).

Ab v1.2.0:
- `themeordner::beispiel_anlegen`: fehlender Ordner → `tomate.png` und `tomate.toml` werden geschrieben; vorhandener Ordner (auch leer) → nichts. Die eingebettete `tomate.toml` liest `theme::lesen` ohne Warnung mit allen Feldern.

Ab v1.5.0:
- Referenz und App stimmen überein: Ein Test in `theme` prüft, dass jedes Feld aus 7.1 als `` `feld` `` auf `site/src/content/docs/themes/reference.md` und `site/src/content/docs/de/themes/reference.md` vorkommt, ein Test in `einstellungsdatei`, dass jeder Schlüssel der Einstellungsdatei auf `site/src/content/docs/settings.md` und `site/src/content/docs/de/settings.md` vorkommt. Die Listen kommen aus dem Code, dieselben Konstanten, mit denen gelesen wird: `theme::Feld::ALLE` und `einstellungsdatei::SCHLUESSEL`; `lesen` meldet jeden Schlüssel außerhalb dieser Listen als unbekannt. Weitere Tests sichern, dass `lesen` jeden Schlüssel der Listen kennt und dass `SCHLUESSEL` genau die Schlüssel der Vorlage enthält. Die Seiten werden über `env!("CARGO_MANIFEST_DIR")` gelesen.

### 13.2 Manuelle Prüfliste

Auf echter Hardware (Windows 11, möglichst Hybrid-GPU) abhaken: vor dem Abschluss von v1.0.0 die Grundliste, vor dem Abschluss jeder weiteren Version deren Punkte unter *Je Version*. Ändert eine Version Verhalten aus der Grundliste, gilt der Punkt in der geänderten Form.

#### Grundliste (v1.0.0, erledigt am 2026-11-29)

**Overlay**
- [ ] Erster Start: Overlay unten rechts im Arbeitsbereich, Fokusphase 1 *bereit*, gedimmt `25:00` mit Startsymbol.
- [ ] Hintergrund durchsichtig, Ziffern deckend, auf der iGPU. Auf der dGPU eines Hybrid-Laptops ist er deckend (bekannte Grenze, Abschnitt 12).
- [ ] Kein Taskleisten-Eintrag, nicht in Alt+Tab, nimmt beim Start keinen Fokus (Tippen in einem Editor geht weiter).
- [ ] Linksklick startet, hält an, setzt fort. Leertaste ebenso (nach einem Klick ins Overlay).
- [ ] Ziehen verschiebt ohne Primäraktion. Halb über den Rand gezogen, rutscht es zurück.
- [ ] `Strg`+Mausrad: 10 %-Schritte, 50 % und 300 % als Grenze, um die Mitte.
- [ ] Position und Größe nach Neustart gleich. Monitor abstecken: Overlay kommt zurück.
- [ ] Zeit zappelt nicht (gleich breite Ziffern), `180:00` passt bei 50 %.
- [ ] Alt+F4 aufs Overlay bewirkt nichts.
- [ ] Immer-im-Vordergrund an/aus wirkt sofort.
- [ ] Click-through an: Klicks gehen durch, Overlay bleibt sichtbar. Aus nur übers Tray. Nach Neustart aus.

**Tray und Menü**
- [ ] Links- und Rechtsklick aufs Tray-Icon und Rechtsklick aufs Overlay zeigen dasselbe Menü.
- [ ] `Umschalt+F10` und Menütaste öffnen das Menü an der oberen linken Ecke, `Esc` schließt.
- [ ] Ausgrauen von *Phase zurücksetzen* und *Neu beginnen* stimmt.
- [ ] Tooltip aktualisiert sich sekündlich, auch bei ausgeblendetem Overlay.
- [ ] Bei offenem Menü friert die Zahl ein, danach springt sie auf den richtigen Wert.
- [ ] Explorer neu starten: Tray-Icon kommt wieder.
- [ ] Tray-Icon wechselt Farbe je Phase, gedimmt bei *angehalten*/*bereit*.

**Hinweis**
- [ ] Ablauf einer Fokusphase (Dauer 1 min): Klang *Fokus endet*, dreimal Aufblinken in Pausenfarbe, Pause läuft.
- [ ] Ablauf einer Pause: Klang *Pause endet*, Fokusphase *bereit*, `+00:00` zählt hoch.
- [ ] *Ton* im Menü aus: kein Klang. App im Lautstärkemixer sichtbar.
- [ ] Vollbild-Video bzw. Spiel im Vordergrund: kein Klang, Aufblinken bleibt.
- [ ] Ausgeblendet mit *Overlay bei Phasenwechsel einblenden* an: Overlay erscheint ohne Fokus und blinkt.
- [ ] Standby über einen Ablauf hinweg: nach dem Aufwachen genau ein Hinweis, Stand stimmt.

**Themes**
- [ ] *Dunkel*/*Hell* wechseln sofort, Wahl bleibt nach Neustart.
- [ ] Theme mit `schrift = "inter"` und `"jetbrains_mono"`: Zeit zappelt nicht, auch bei 50 % gut lesbar.
- [ ] Eigenes Theme mit Bild (großes Handyfoto, hochkant mit EXIF-Drehung): richtig gedreht, mittig beschnitten, Deckkraft wirkt, kein Absturz.
- [ ] Theme mit Syntaxfehler ausgegraut mit Zeilennummer, Bild gelöscht → `(Bild fehlt)`.
- [ ] Tray-Zeichen `☢` und `🍅` einfarbig in der Akzentfarbe, `👍🏽` ergibt den Kreis.
- [ ] *Theme-Ordner öffnen* legt den Ordner an und öffnet ihn.

**Einstellungen**
- [ ] Erster Start legt die kommentierte Datei an.
- [ ] Änderung im Fenster wirkt und steht sofort in der Datei, Kommentare bleiben.
- [ ] Hand-Änderung im Editor wirkt innerhalb von etwa 1 s.
- [ ] `fokus_minuten = 500`: Fehlerzeile im Menü, Tooltip-Zeile, Balken im Fenster, 25 verwendet.
- [ ] Syntaxfehler: alte Werte bleiben, App schreibt nicht (Overlay verschieben ändert die Datei nicht).
- [ ] Fenster öffnet auch bei ausgeblendetem Overlay, ein zweites *Einstellungen …* holt es nach vorn.
- [ ] Zeile *Grafik* zeigt den Renderer.

**Plattform**
- [ ] Zweiter Start: keine zweite Instanz, laufendes Overlay erscheint vor verdeckenden Fenstern (auch ohne *Immer im Vordergrund*), ohne Fokus, und blinkt.
- [ ] *Mit Windows starten*: Eintrag im Task-Manager unter *Autostart-Apps*, nach Abmelden/Anmelden läuft die App.
- [ ] Overlay verschieben und sofort abmelden: Position ist gespeichert.
- [ ] Erzwungener Panic (Testbuild): `absturz.txt` und MessageBox.
- [ ] Release-Build unter 6,5 MB (ab v1.1.0: 7 MB, jeweils dezimal), `cargo tree -d` ohne doppelte `skrifa`/`vello_cpu`. Ab v1.3.0 prüft das die Pipeline (Abschnitt 14.2), der Punkt fällt weg.

#### Je Version

**v1.1.0 Theme-Editor**
- [ ] *Dunkel* aktiv: alle Felder unter der Theme-Auswahl ausgegraut, Hinweis „Eingebautes Theme – nicht änderbar“.
- [ ] *Als eigenes Theme kopieren* von *Dunkel*: Zeile mit „Dunkel Kopie“, *Anlegen* legt `dunkel-kopie.toml` an (vollständig, kommentiert, `bild`/`tray_zeichen` auskommentiert), das Theme ist aktiv, der Editor frei. Ohne vorhandenen Theme-Ordner wird er angelegt.
- [ ] Name „dunkel“, „HELL“ oder ein vorhandener Name: *Anlegen* gesperrt, „Name schon vergeben“.
- [ ] Kopie eines eigenen Themes: Kommentare der Quelle bleiben, nur `name` neu, Bild wird weiter angezeigt.
- [ ] Farbe ändern: Overlay sofort neu, Datei etwa 1 s nach dem letzten Ziehen geschrieben, Kommentare bleiben. Fenster sofort nach einer Änderung schließen: Wert steht in der Datei.
- [ ] Deckkraft-Regler: Durchsicht ändert sich sofort, Ziffern bleiben deckend, Datei enthält `hintergrund = "#RRGGBBAA"`.
- [ ] Schrift wechseln wirkt sofort.
- [ ] *Bild wählen …*: Dialog mit JPG/PNG-Filter, Bild landet im Theme-Ordner, `bild` relativ. Zweites Bild gleichen Namens mit anderem Inhalt wird zu `…-2.…`. ✕ entfernt das Feld, die Datei bleibt. Bild im Explorer löschen → `(Bild fehlt)`.
- [ ] Tray-Zeichen: Emoji-Leiste (Win + .) funktioniert im Feld, 🍅 erscheint im Tray, `👍🏽` ergibt ⚠ „nicht darstellbar“ und den Kreis, leeres Feld entfernt `tray_zeichen`.
- [ ] Name leeren oder auf einen vergebenen setzen: ⚠ darunter, Menü zeigt weiter den alten Namen, nach dem Schließen ist der alte Name wieder da.
- [ ] Ungültigen Wert von Hand eintragen (`fokus = "#GGG"`): ⚠ mit Grund im Editor, Änderung im Editor ersetzt ihn.
- [ ] Syntaxfehler in die aktive Theme-Datei tippen: *Dunkel* gilt, Editor gesperrt, die App schreibt nicht in die Datei.
- [ ] Datei schreibgeschützt: ⚠-Zeile in *Aussehen*, Wert gilt im Speicher.
- [ ] Farbe ändern und sofort *Beenden* bzw. sofort abmelden: Wert steht in der Datei.
- [ ] Fensterhöhe passt sich an (Kopierzeile ein/aus), Breite bleibt.

**v1.1.1 tray-icon 0.27 / muda 0.22**
- [ ] Tray-Menü mit Links- und Rechtsklick, Häkchen, *Theme ▸*, Tooltip, Icon-Farbe je Phase wie in der Grundliste.
- [ ] Nach dem Überfahren des Tray-Icons sinkt die CPU-Last der App im Task-Manager wieder auf etwa 0 % (kein dauerhafter 15-ms-Timer).

**v1.2.0 Beispiel-Theme**
- [ ] Theme-Ordner umbenennen, App starten: Ordner mit `tomate.toml` und `tomate.png` ist da, aktiv bleibt *Dunkel*, *Tomate* steht in *Theme ▸* und in *Aussehen*.
- [ ] *Tomate* wählen: Ranken-Muster, Farben, JetBrains Mono, 🍅 im Tray wie in 7.3, über hellem und dunklem Desktop lesbar.
- [ ] `tomate.toml` löschen, neu starten: bleibt weg. Ordner löschen, neu starten: kommt zurück.
- [ ] *Tomate* im Theme-Editor ändern geht ohne Kopie.

**v1.3.0 Build-Pipeline**
- [ ] Push auf `main` und ein PR: alle Prüfungen grün, Workflow-Artefakt mit der Exe (Version `0.0.0-dev` im Einstellungsfenster).
- [ ] Absichtlicher Fehler (z. B. `cargo fmt` verletzt) lässt den Lauf scheitern.
- [ ] Tag `v1.3.0` auf `main`: Release-Entwurf mit Exe, `rusty-pomodoro-overlay.cdx.json` und `SHA256SUMS.txt`, die Exe zeigt `1.3.0`. Prüfsumme stimmt mit `Get-FileHash`.
- [ ] Tag `v1.3` (kein SemVer) und ein Tag auf einem Commit außerhalb von `main` brechen mit klarer Meldung ab. `vX.Y.Z-rc.1` ergibt ein Pre-release.

**v1.3.1 App-Icon**
- [ ] Explorer zeigt das Icon an der Exe, Eigenschaften → Details zeigen die VERSIONINFO (Beschreibung, Produkt, Copyright, Version).
- [ ] Einstellungsfenster: Titelleiste, Taskleiste und Alt+Tab zeigen das App-Icon, auch in der Taskleiste scharf (sonst Nachbesserung aus 2.4). Kein egui-Logo mehr.
- [ ] Bei 16 px (Explorer, Liste) ist die vereinfachte Zeichnung zu sehen.
- [ ] Das Overlay erscheint weiter nicht in Taskleiste und Alt+Tab, das Tray-Icon zeigt weiter die Phase.

**v1.4.0 Windows-Installer**
- [ ] Setup ohne Adminrechte, Ziel `%LOCALAPPDATA%\Programs\Rusty Pomodoro Overlay\`, Sprache nach Windows (Deutsch/Englisch), kein Sprachdialog.
- [ ] Startmenü-Eintrag direkt unter *Programme* mit App-Icon, keine Desktop-Verknüpfung, kein Ordner.
- [ ] „Mit Windows starten“ angehakt: `Run`-Wert zeigt in Anführungszeichen auf die installierte Exe. Nicht angehakt: ein vorhandener Wert bleibt unangetastet, es entsteht kein leerer Wert.
- [ ] Abschlusskästchen „Rusty Pomodoro Overlay starten“ startet die App. Läuft sie schon, erscheint die laufende (zweiter Start).
- [ ] Setup und Deinstaller bei laufender App: Meldung, Warten mit OK/Abbrechen, nach *Beenden* im Menü geht es weiter. Der `AppMutex` mit `Local\` greift.
- [ ] *Apps & Features*: Name, Herausgeber `ckroeger`, Version, Icon, Link aufs Repo.
- [ ] Update über eine ältere Version: gleicher Ordner, ein Eintrag, frühere Wahl bei „Mit Windows starten“ vorbelegt. Ältere über neuere geht ohne Warnung.
- [ ] Deinstallieren: Programmordner und Verknüpfung weg, `Run`-Wert weg (auch wenn ihn die App statt des Setups gesetzt hat), `%USERPROFILE%\.rusty_pomodoro_overlay\` bleibt.
- [ ] *(iGPU)* Nach der Installation zeigt die Zeile *Grafik* im Einstellungsfenster die iGPU, ohne Einstellungen → Grafik anzufassen; dort steht die installierte Exe mit *Energiesparmodus*. Ein vorher von Hand gesetztes *Hohe Leistung* bleibt. Nach dem Deinstallieren ist der Eintrag weg.
- [ ] SmartScreen-Warnung erscheint wie in der Doku beschrieben, „Trotzdem ausführen“ geht.

**v1.5.0 GitHub Page**
- [ ] Seite unter `https://ckroeger.github.io/rusty-pomodoro-overlay/` auf Englisch, `/de/` auf Deutsch, Umschalter, heller und dunkler Modus, Logo und Favicon, GitHub-Link.
- [ ] Jede Seite gibt es in beiden Sprachen, alle Screenshots aus 14.5 sind da und zeigen den aktuellen Stand.
- [ ] *Download* führt zum neuesten Release, *Create a theme* zum Tutorial.
- [ ] Die zwei Links im Einstellungsfenster öffnen Tutorial und Startseite auf Deutsch im Standardbrowser.
- [ ] Das Tutorial lässt sich Schritt für Schritt mit der App nachmachen (*Tomate* kopieren als *Meine Tomate*, Werte ändern, Datei im Texteditor).
- [ ] Veröffentlichen des Releases bringt die Seite live; ein PR baut sie nur.

---

## 14. Build und Auslieferung

### 14.1 Wege zum Nutzer

| ab | Weg | Woher |
|---|---|---|
| v1.0.0 | `cargo install --path .` aus dem Quelltext | Repo |
| v1.3.0 | nackte Exe `rusty-pomodoro-overlay.exe` (portabel) | Anhang am GitHub-Release |
| v1.4.0 | Installer `rusty-pomodoro-overlay-setup.exe` (empfohlen) | Anhang am GitHub-Release |

Nichts ist signiert. Nicht vorgesehen: winget (später gewünscht, kann auf denselben Inno-Installer zeigen), Microsoft Store, Signieren.

### 14.2 Build-Pipeline *(ab v1.3.0)*

GitHub Actions, eine Datei `.github/workflows/build.yml`, ein Job auf `windows-latest`. Rust **stable**, wie der Runner es mitbringt, keine feste Version. Abhängigkeiten und Build-Ergebnisse zwischengespeichert mit `Swatinem/rust-cache`.

**Auslöser:** Push auf `main`, Pull Request gegen `main`, Handstart (`workflow_dispatch`), Push eines Tags `v*`.

**Schritte** in dieser Reihenfolge; jeder bricht bei einem Fehler ab, außer wo anders angegeben:

1. Checkout mit ganzer Historie (`fetch-depth: 0`, für die Prüfung auf `main`).
2. *Nur im Tag-Lauf:* Tag prüfen und Version setzen (Abschnitt 14.3).
3. `cargo fmt --check`
4. `cargo clippy --all-targets -- -D warnings`
5. `cargo test` (enthält `tests/zeilenenden.rs` und ab v1.5.0 den Abgleich mit der Referenz, Abschnitt 13.1)
6. `cargo build --release`
7. Größe: `target\release\rusty-pomodoro-overlay.exe` kleiner als 7 000 000 Byte, sonst Abbruch mit der Ist-Größe in der Meldung.
8. `cargo tree -d` führt weder `skrifa` noch `vello_cpu` als doppelte Crate (Zeile ohne Einrückung), sonst Abbruch. Im umgekehrten Baum darunter dürfen sie stehen (`vello_cpu` nutzt ein doppeltes Crate).
9. `cargo audit` (RustSec, `cargo-audit` per `taiki-e/install-action`): Eine bekannte Lücke ist nur eine **Warnung**, außer im **Tag-Lauf**: Dort bricht sie ab. „Unmaintained“-Hinweise bleiben überall Warnungen.
10. *(ab v1.4.0)* Installer bauen (Abschnitt 14.4): `iscc /DAppVersion=<version> installer\rusty-pomodoro-overlay.iss`, Ergebnis `rusty-pomodoro-overlay-setup.exe`. Inno Setup ist auf `windows-latest` vorinstalliert.
11. *Ohne Tag:* Workflow-Artefakt mit der Release-Exe (Version `0.0.0-dev`) und ab v1.4.0 dem Installer, **7 Tage** aufbewahrt, ohne SBOM.
12. *Nur im Tag-Lauf:* Release-Entwurf (Abschnitt 14.3).

Größe und `cargo tree -d` fallen damit aus der manuellen Prüfliste.

### 14.3 Version und Release *(ab v1.3.0)*

- **Das Tag ist die einzige Quelle der Version.** Auf `main` steht in `Cargo.toml` fest `version = "0.0.0-dev"` (umgestellt mit v1.3.0). Für ein Release wird `Cargo.toml` nicht angefasst.
- **Gültige Tags:** nur `v` + SemVer, z. B. `v1.3.0` oder `v1.3.0-rc.1` (Muster `^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z.-]+)?$`). Sonst Abbruch mit der Meldung `Tag <tag> ist keine gültige Version (erwartet vX.Y.Z)`.
- Das getaggte Commit muss auf `main` liegen (`git merge-base --is-ancestor <commit> origin/main`), sonst Abbruch mit `Tag <tag> liegt nicht auf main`.
- **Version setzen:** Die Pipeline ersetzt vor dem Build in `Cargo.toml` die Zeile `version = "0.0.0-dev"` durch die Version ohne `v`; `Cargo.lock` zieht der Build nach. Nichts davon wird zurück committet.
- **Release-Entwurf** nach allen Prüfungen, als **Draft**, Text automatisch von GitHub (`--generate-notes`). Ein Tag mit Vorab-Zusatz (`-rc.1`) ergibt ein **Pre-release**. Anhänge:
  - `rusty-pomodoro-overlay.exe`
  - *(ab v1.4.0)* `rusty-pomodoro-overlay-setup.exe`
  - `rusty-pomodoro-overlay.cdx.json`: SBOM im Format CycloneDX JSON aus `cargo-cyclonedx`, Crates des Release-Builds ohne Dev-Abhängigkeiten
  - `SHA256SUMS.txt`: SHA-256 aller anderen Anhänge, eine Zeile `<hash>  <datei>` je Datei (Format von `sha256sum`, Hash in Kleinbuchstaben)
- **Ablauf für ein Release:** Tag `vX.Y.Z` auf ein Commit auf `main` setzen und pushen, den Entwurf prüfen, von Hand veröffentlichen. Ab v1.5.0 bringt das Veröffentlichen auch die Projektseite live (Abschnitt 14.5).
- Bis einschließlich v1.2.0 gilt noch: Version von Hand in `Cargo.toml`, Tag von Hand, kein Release-Anhang.
- Nicht vorgesehen: `cargo auditable`, SPDX, Signieren.

### 14.4 Windows-Installer *(ab v1.4.0)*

Technik **Inno Setup** (Vergleich in [Techniken für einen Windows-Installer](docs/wayfinder/features-nach-v1/research/04-installer-techniken.md)), Skript `installer/rusty-pomodoro-overlay.iss`, Version per `/DAppVersion=…` aus der Pipeline.

**Installation**
- **Pro Benutzer ohne Adminrechte** (`PrivilegesRequired=lowest`), Ziel `%LOCALAPPDATA%\Programs\Rusty Pomodoro Overlay\` (`DefaultDirName={autopf}\Rusty Pomodoro Overlay`), nur x64.
- Ordnerauswahl nur bei der Erstinstallation (`DisableDirPage=auto`), keine Seite für den Startmenü-Ordner (`DisableProgramGroupPage=yes`).
- **Zusätzliche Aufgabe „Mit Windows starten“**, standardmäßig **aus** (`Flags: unchecked`). Angehakt schreibt sie denselben Wert wie die App (Abschnitt 10.3): `RustyPomodoroOverlay` unter `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, Pfad der installierten Exe in Anführungszeichen. Nicht angehakt bleibt ein vorhandener Wert unangetastet, und es entsteht kein leerer Wert.
- **Abschlussseite:** Kästchen „Rusty Pomodoro Overlay starten“, standardmäßig an (`[Run]` mit `postinstall nowait skipifsilent`). Läuft schon eine Instanz, greift der Mutex wie bei jedem zweiten Start (Abschnitt 10.2).
- **Verknüpfungen:** genau eine, im Startmenü direkt unter *Programme* (`{autoprograms}\Rusty Pomodoro Overlay`). Kein Ordner, keine Deinstallieren-Verknüpfung, keine Desktop-Verknüpfung und kein Kästchen dafür.
- **Icon:** das App-Icon (Abschnitt 2.4) für die Verknüpfung (aus der Exe), *Apps & Features* (`UninstallDisplayIcon={app}\rusty-pomodoro-overlay.exe`) und das Setup selbst (`SetupIconFile=..\assets\app-icon.ico`).
- **Apps & Features:** Name „Rusty Pomodoro Overlay“, Herausgeber `ckroeger`, Link `https://github.com/ckroeger/rusty-pomodoro-overlay`, Version aus dem Tag.

**Laufende Instanz**
- `AppMutex=Local\rusty_pomodoro_overlay`, `CloseApplications=no`. Setup und Deinstaller melden, dass die App läuft, und warten mit OK/Abbrechen, bis sie über *Beenden* geschlossen ist. Der Installer schließt nichts selbst.
- Meldung (`[Messages]` `SetupAppRunningError` und `UninstallAppRunningError`): Deutsch „Rusty Pomodoro Overlay läuft noch. Bitte im Menü des Tray-Icons auf Beenden klicken und dann OK wählen.“, Englisch „Rusty Pomodoro Overlay is still running. Please click Beenden (Quit) in the tray icon menu, then choose OK.“

**Deinstallieren**
- Entfernt Programmordner und Startmenü-Verknüpfung vollständig.
- Entfernt den `Run`-Wert **immer**, egal ob Setup oder App ihn gesetzt hat: `[Code]` mit `RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'RustyPomodoroOverlay')` in `CurUninstallStepChanged` bei `usUninstall`. Einträge mit `Tasks:` gelten nur bei gewählter Aufgabe und reichen dafür nicht.
- Entfernt außerdem den GPU-Eintrag der installierten Exe: `RegDeleteValue(HKCU, 'Software\Microsoft\DirectX\UserGpuPreferences', ExpandConstant('{app}\rusty-pomodoro-overlay.exe'))` an derselben Stelle (Abschnitt 2.1).
- `%USERPROFILE%\.rusty_pomodoro_overlay\` (Einstellungen, Themes, `absturz.txt`) **bleibt immer** stehen. Die Doku nennt den Pfad zum Aufräumen von Hand.

**Update**
- Feste `AppId` (eine GUID, einmal erzeugt, **nie ändern**): gleicher Ordner, ein Eintrag in *Apps & Features*, die frühere Wahl bei „Mit Windows starten“ ist vorbelegt (`UsePreviousTasks`, Voreinstellung von Inno).
- Eine ältere Version über eine neuere ist ohne Warnung erlaubt.

**Sprache**
- Deutsch und Englisch, automatisch nach der Windows-Anzeigesprache (`LanguageDetectionMethod=uilanguage`), kein Dialog (`ShowLanguageDialog=no`), Deutsch als Rückfall (erste Sprache in `[Languages]`).
- Eigene Texte (`[CustomMessages]`) in beiden Sprachen: Aufgabe „Mit Windows starten“ / „Start with Windows“, Abschlusskästchen „Rusty Pomodoro Overlay starten“ / „Launch Rusty Pomodoro Overlay“, dazu die Meldung zur laufenden Instanz oben. Die App selbst bleibt nur Deutsch.

**Unsigniert:** SmartScreen warnt beim ersten Start des Setups. Die Doku erklärt „Weitere Informationen“ → „Trotzdem ausführen“ und das Prüfen mit `SHA256SUMS.txt`.

### 14.5 Projektseite *(ab v1.5.0)*

Projektseite und ganze Doku auf GitHub Pages, Adresse `https://ckroeger.github.io/rusty-pomodoro-overlay/`, keine eigene Domain. Die SPEC bleibt maßgeblich.

**Technik**
- **Astro Starlight** im Ordner `site/`, npm mit eingechecktem `package-lock.json`, Node LTS.
- Sprachen über Starlight-i18n: **Englisch** ist Standard unter `/` (Root-Locale), **Deutsch** unter `/de/`, Umschalter von Starlight. Jede Seite gibt es zum Release in beiden Sprachen, die Dateinamen (und damit die Pfade) sind in beiden gleich.
- Aussehen: Akzentfarbe ist das Tomatenrot `#F2553A` aus *Tomate*, heller und dunkler Modus, App-Icon (`assets/app-icon-256.png`) als Logo und Favicon, GitHub-Link oben rechts. Das Logo liest Starlight direkt aus `assets/`; fürs Favicon kopiert `npm run dev`/`npm run build` die Datei vorher nach `site/public/favicon.png` (nicht eingecheckt), damit es nur eine Quelle gibt.

**Aufbau** (`site/src/content/docs/`, Deutsch gleich unter `de/`)

| Datei | Seite (en / de) | Inhalt |
|---|---|---|
| `index.mdx` | Start | Vorlage `splash`: Logo, ein Satz zur App, großer Screenshot des Overlays mit *Tomate*, Buttons „Download“ (neuestes Release, `…/releases/latest`) und „Create a theme“ (Tutorial), vier Kacheln: Overlay, Tray-Menü, Themes, Autostart |
| `installation.md` | Installation | Installer (empfohlen), nur die Exe, `cargo install`; SmartScreen-Warnung mit „Trotzdem ausführen“; Prüfsummen; Deinstallieren und was bleibt (Datenordner); iGPU bevorzugen; Autostart (Abschnitt 12.1) |
| `usage.md` | Usage / Bedienung | Bedienung des Overlays, Menü mit Screenshot |
| `settings.md` | Settings / Einstellungen | Einstellungsfenster mit Screenshot, Einstellungsdatei, Referenz **aller** Schlüssel |
| `themes/tutorial.md` | Themes ▸ Tutorial / Anleitung | Teil 1 im Theme-Editor: *Tomate* als eigenes Theme kopieren (*Meine Tomate*), dann Akzentfarben, Deckkraft, Schrift, Bild, Tray-Zeichen ändern, je mit Screenshot. Teil 2: dieselbe Datei im Texteditor, `tomate.toml` als kommentiertes Beispiel |
| `themes/reference.md` | Themes ▸ Reference / Referenz | alle Felder (7.1), Hintergrundbild (7.5), Tray-Zeichen (7.6) |

**Deutsche App, englischer Text:** UI-Texte (*kursiv*) und Schlüssel (`Code`) stehen wörtlich wie in der App, beim ersten Vorkommen je Seite mit englischer Übersetzung in Klammern, z. B. *Einstellungen …* (Settings …). Die Referenzseiten beschreiben jeden Schlüssel auf Englisch.

**Screenshots:** von Hand mit dem Snipping Tool (es zeigt die Durchsicht), ein Satz für beide Sprachen, PNG unter `site/src/assets/screenshots/`, ruhiger Desktop-Hintergrund, Overlay mit *Tomate*. Neu aufgenommen, wenn eine Version das Aussehen ändert. Checkliste:

- [ ] `overlay-tomate.png`: Overlay mit *Tomate*, Fokusphase läuft (Start)
- [ ] `menue.png`: offenes Tray-Menü (Usage)
- [ ] `einstellungen.png`: ganzes Einstellungsfenster mit *Tomate* (Settings)
- [ ] `tutorial-kopieren.png`: Kopierzeile mit „Meine Tomate“
- [ ] `tutorial-farben.png`: offener Farbknopf bei *Fokus*
- [ ] `tutorial-deckkraft.png`: Deckkraft-Regler und Overlay daneben
- [ ] `tutorial-schrift.png`: offene Schriftauswahl
- [ ] `tutorial-bild.png`: Feld *Bild* mit gewähltem Bild und Overlay
- [ ] `tutorial-tray.png`: Feld *Tray-Zeichen* und das Tray-Icon
- [ ] `tutorial-ergebnis.png`: Overlay mit *Meine Tomate*

**Veröffentlichung:** eigener Workflow `.github/workflows/seite.yml`.
- Auslöser: Push auf `main` und Pull Request gegen `main` (nur bauen, zur Prüfung), `release: published` und Handstart `workflow_dispatch` (bauen **und** veröffentlichen).
- Job *bauen* auf `ubuntu-latest`: Node LTS, `npm ci` und `npm run build` in `site/`; bei Release und Handstart zusätzlich `actions/upload-pages-artifact` mit `site/dist`.
- Job *veröffentlichen* nur bei Release und Handstart: `actions/deploy-pages`, Umgebung `github-pages`, Rechte `pages: write` und `id-token: write`.
- Einmalig von Hand: In den Repo-Einstellungen unter *Pages* als Quelle „GitHub Actions“ wählen. Kein Branch `gh-pages`. Unter *Environments ▸ github-pages* zusätzlich Tags `v*` erlauben, denn der Lauf zu `release: published` läuft auf dem Tag, und die Umgebung lässt anfangs nur `main` zu.

**Einklang:** Wer Verhalten, Felder oder Oberfläche ändert, passt im selben Commit SPEC und beide Sprachfassungen an. Ein `cargo test` prüft, dass jeder Schlüssel aus Theme-Dateien und Einstellungsdatei auf beiden Referenzseiten steht (Abschnitt 13.1).

**Links aus der App:** zwei, im Einstellungsfenster (Abschnitt 8.5). Kein neuer Menüpunkt.
