---
title: App-Icon
labels: [wayfinder:prototype]
status: closed
assignee: ckr
blocked_by: []
---

# App-Icon

## Question

Wie sieht das App-Icon aus, und wie kommt es in die Exe? Bisher hat die Exe kein eingebettetes Icon (Explorer, Taskleiste, Alt+Tab zeigen das Standard-Symbol), das Tray-Icon wird zur Laufzeit gezeichnet (Kreis oder `tray_zeichen` in der Akzentfarbe, SPEC 7.6). Lehnt sich das App-Icon an den Tray-Kreis an oder ist es ein eigenes Motiv? Welche Größen enthält die `.ico` (16 bis 256 px), wie wird sie eingebettet (`build.rs` mit z. B. `winresource`/`embed-resource`, Wirkung auf Exe-Größe und `cargo tree -d`), bekommt das Einstellungsfenster dasselbe Fenstersymbol? Mit welcher Version wird es ausgeliefert (spätestens mit dem Installer)? Ergebnis: Entwürfe zum Vergleichen, gewähltes Motiv als Datei unter `assets/`, Verhalten für die SPEC.

## Kontext

- Fehlen festgestellt beim Grilling zu [Windows-Installer](05-windows-installer.md) (2026-11-29). Der Installer nimmt das App-Icon der Exe für Startmenü-Verknüpfung, *Apps & Features* und `SetupIconFile`.
- Tray-Icon und Akzentfarben: [SPEC.md](../../../../SPEC.md) Abschnitt 7.5/7.6.
- Größengrenze der Release-Exe: 7 MB (angehoben in [Beispiel-Theme](07-beispiel-theme.md)), geprüft von der [Build-Pipeline](03-build-pipeline.md).
- Spätestens mit v1.5.0: Die [GitHub Page mit Theme-Tutorial](09-theme-tutorial-page.md) nutzt das App-Icon als Logo und Favicon.
- Möglich, nicht festgelegt: ein Tomaten-Motiv passend zum Beispiel-Theme ([Aussehen von Tomate](12-aussehen-tomate.md)).

## Resolution

Entschieden im Prototyp und Grilling am 2026-11-29. Prototyp (fünf Varianten in nachgebauten Windows-Umgebungen, gewählt **E**): Branch [`prototype/08-app-icon`](https://github.com/ckroeger/rusty-pomodoro-overlay/tree/prototype/08-app-icon/prototype/08-app-icon), Datei `prototype/08-app-icon/index.html`. Fakten zum Einbetten und zum Fenstersymbol hat ein Agent am Quellcode (eframe 0.37, egui-winit 0.37, winit 0.30.13, winresource 0.1.34, embed-resource 3.0.12) und in Scratch-Kopien geprüft.

- **Version:** v1.3.1, zwischen Build-Pipeline (v1.3.0) und Windows-Installer (v1.4.0).
- **Motiv:** rostfarbenes Zahnrad (`#B7410E`, allgemein, nicht das Rust-Logo) mit hellem Zifferblatt (`#F4EDE6`), roter Fokus-Torte (`#E5534B`, 150°) und dunklem Zeiger mit Nabe (`#1E1E1E`). Fest, unabhängig vom Theme.
- **Zwei Zeichnungen:** ab 32 px die volle (10 Zähne, Zeiger, Nabe); für 16, 20, 24 px eine vereinfachte (8 breitere Zähne, schmalerer Ring, größeres Zifferblatt, nur die Torte). Maße als Vorlage im Prototyp (`VARIANTS.D` und `VARIANTS.E.small`, viewBox 256).
- **`.ico`:** Größen 16, 20, 24, 32, 40, 48, 64, 256. 256 PNG-komprimiert, die übrigen 32-bit-BMP (BGRA mit AND-Maske), wie von Windows erwartet.
- **Erzeugung:** einmalig mit `examples/app_icon_erzeugen.rs` (`cargo run --example app_icon_erzeugen`), nur mit vorhandenen Crates: `vello_cpu` rastert die als Pfade beschriebenen Zeichnungen, `image` schreibt PNG, den `.ico`-Container schreibt das Beispiel selbst. Ergebnisse eingecheckt: `assets/app-icon.ico`, `assets/app-icon-256.png`. Quelle des Motivs ist der Code; gleiches Muster wie `klaenge_erzeugen.rs`.
- **Einbetten:** `build.rs` mit `winresource` (`default-features = false`, nur `version_check` dazu, keine neuen Einträge in `cargo tree -d`), `set_icon("assets/app-icon.ico")`. Exe etwa 56 KB größer (gemessen), weit unter 7 MB. Fehlt `rc.exe` (Windows SDK), **bricht der Build ab**; die SPEC nennt das Windows SDK als Build-Voraussetzung. Auf `windows-latest` vorhanden (SDK 10.0.26100.0).
- **VERSIONINFO** (in `build.rs` überschrieben): *FileDescription* und *ProductName* „Rusty Pomodoro Overlay“, *CompanyName* `ckroeger`, *LegalCopyright* `© ckroeger`, *OriginalFilename* `rusty-pomodoro-overlay.exe`, Sprache neutral. Version automatisch aus `CARGO_PKG_VERSION`: Tag ergibt z. B. `1.3.1`, `main` ergibt Text `0.0.0-dev` und Zahl 0.0.0.0 (kein Fehler).
- **Fenstersymbol:** `with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/app-icon-256.png")))` am Haupt-Viewport. Ersetzt das egui-Logo, das eframe sonst ungefragt aufs erste aktive Fenster setzt; das Einstellungsfenster erbt es vom Eltern-Viewport. Das Overlay erscheint nicht in Taskleiste und Alt+Tab (`with_taskbar(false)`, `WS_EX_TOOLWINDOW`). Das PNG steckt damit ein zweites Mal in der Exe (etwa 13 KB).
- **Prüfliste:** Titelleiste, Taskleiste und Alt+Tab des Einstellungsfensters zeigen das App-Icon, auch in der Taskleiste scharf (winit setzt per `with_icon` nur ICON_SMALL; ICON_BIG setzt eframe nur aufs erste aktive Fenster). Explorer, Startmenü und *Apps & Features* zeigen es; Eigenschaften → Details zeigen die VERSIONINFO. Nur bei Unschärfe: Nachbesserung über `LoadImageW` aus der Exe-Ressource und `WM_SETICON` (ICON_BIG/ICON_SMALL) auf den HWND des Einstellungsfensters.
- **Tray-Icon:** unverändert (SPEC 7.6); es zeigt die Phase, das App-Icon die App.
- **Weiterverwendung:** Der [Windows-Installer](05-windows-installer.md) nimmt das Icon der Exe (Verknüpfung, *Apps & Features*, `SetupIconFile` = `assets/app-icon.ico`). Die [GitHub Page mit Theme-Tutorial](09-theme-tutorial-page.md) nimmt `assets/app-icon-256.png` als Logo und Favicon.
- **Verworfen:** Phasenring (zwei rote Kreise neben dem Tray), Tomate, Overlay-Miniatur (unter 32 px unlesbar); `embed-resource` (vier neue Duplikate, keine automatische VERSIONINFO); `.ico` bei jedem Build erzeugen; `resvg` + `ico` als Dev-Abhängigkeiten; Warnen und ohne Icon weiterbauen.
