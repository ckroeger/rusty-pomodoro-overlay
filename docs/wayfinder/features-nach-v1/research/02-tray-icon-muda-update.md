# Recherche: Update auf tray-icon 0.27 / muda 0.22

Ticket: [02 – Was ändert sich mit tray-icon 0.27 / muda 0.22?](../tickets/02-tray-icon-muda-update.md) · Stand: 2026-11-29

## Frage

Was ändert sich für die App beim Update von `tray-icon` 0.26.1 / `muda` 0.21.2 auf `tray-icon` 0.27.0 / `muda` 0.22.0? Betroffene API, Abhängigkeiten, Binärgröße, Rust-Version, Verträglichkeit mit eframe/winit 0.37, nützliche Fehlerbehebungen. Braucht das Update eine eigene Entscheidung?

## Kurzantwort

- **Eine Codezeile ändert sich.** `MenuEvent::set_event_handler` nimmt jetzt `Option<Arc<dyn Fn(MenuEvent) + Send + Sync>>`. Der Closure in `src/tray.rs` muss in `Arc::new(…)` stehen. Alles andere, was die App nutzt, ist unverändert.
- **Abhängigkeiten gleich.** `cargo tree -d` liefert dieselben Duplikate wie v1. `once_cell` fällt bei `tray-icon` weg, bleibt aber über `ahash` (egui) im Baum.
- **Exe 2 048 B kleiner** (6 484 992 → 6 482 944 B).
- **Build, Clippy und alle Tests grün** (99 + 1 Tests).
- **Rust-Version:** beide Crates verlangen jetzt 1.92 statt 1.90. Lokal läuft 1.100. Das Projekt setzt kein `rust-version`.
- **Eine Fehlerbehebung betrifft die App:** Unter Windows lief nach dem Überfahren des Tray-Icons ein 15-ms-Timer weiter, bis zum nächsten Überfahren. Das weckt den Haupt-Thread (Message-Pump von winit) rund 66-mal pro Sekunde. 0.27 stoppt ihn. Nicht gemessen.
- **Empfehlung:** Update ohne eigene Entscheidung. Es ist ein mechanischer Schritt (Cargo.toml, eine Zeile Code, SPEC 2.2 nachziehen).

## Geprüfte Versionen

| Crate | alt | neu | veröffentlicht | `rust-version` alt → neu |
|---|---|---|---|---|
| `tray-icon` | 0.26.1 | 0.27.0 | 2026-11-25 ([crates.io](https://crates.io/crates/tray-icon/0.27.0)) | 1.90 → 1.92 |
| `muda` | 0.21.2 | 0.22.0 | 2026-11-25 ([crates.io](https://crates.io/crates/muda/0.22.0)) | 1.90 → 1.92 |

`rust-version` aus den `Cargo.toml` der Crates im lokalen Registry-Cache. `tray-icon` 0.27 hängt fest an `muda` 0.22 (`[dependencies.muda] version = "0.22"`), beide gehen nur zusammen.

## Änderungen an der genutzten API

Quelle: Changelogs ([tray-icon](https://github.com/tauri-apps/tray-icon/blob/dev/CHANGELOG.md), [muda](https://github.com/tauri-apps/muda/blob/dev/CHANGELOG.md)) und `diff` der Quelltexte 0.26.1↔0.27.0 bzw. 0.21.2↔0.22.0.

| API in der App | Änderung |
|---|---|
| `MenuEvent::set_event_handler` | **Breaking.** Nimmt `Option<MenuEventHandler>` mit `MenuEventHandler = Arc<dyn Fn(MenuEvent) + Send + Sync>`. Gibt den ersetzten Handler zurück. Intern `Mutex` statt `OnceLock`: ein zweiter Aufruf ersetzt den Handler, vorher wurde er still ignoriert ([muda #438](https://github.com/tauri-apps/muda/pull/438), `src/menu_event.rs`). Die App setzt den Handler einmal in `Tray::neu`, dafür ändert sich am Verhalten nichts. |
| `TrayIconEvent::set_event_handler` | unverändert (generischer Closure, weiter `OnceLock`) |
| `TrayIconBuilder`, `with_menu`, `with_menu_on_left_click`, `with_icon`, `build` | unverändert |
| `TrayIcon::set_tooltip`, `set_icon` | unverändert |
| `tray_icon::Icon::from_rgba` | unverändert für Windows. Neu daneben `from_rgba_with_scale`, Windows ignoriert den Faktor ([tray-icon #391](https://github.com/tauri-apps/tray-icon/pull/391)). |
| `ContextMenu::show_context_menu_for_hwnd` | unverändert (nur Doku-Diff in `context_menu.rs`) |
| `Menu`, `Submenu`, `MenuItem`, `CheckMenuItem`, `PredefinedMenuItem::separator`, `append`, `append_items`, `remove_at` | unverändert |
| `set_text`, `set_enabled`, `set_checked` | unverändert |

Nötige Codeänderung in `src/tray.rs` (im Worktree gebaut und getestet):

```rust
use std::sync::Arc;
// …
MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
    let _ = sender.send(e.id);
    wecken.request_repaint();
})));
```

Den Rückgabewert verwirft die App. Er ist nicht `#[must_use]`, Clippy meldet nichts.

## Fehlerbehebungen und Neues, nach Bedeutung für die App

**Betrifft die App:**
- **Hover-Timer läuft weiter** ([tray-icon #393](https://github.com/tauri-apps/tray-icon/pull/393)). In 0.26.1 startet `WM_MOUSEMOVE` über dem Icon einen Timer (`SetTimer(…, 15, …)`, `platform_impl/windows/mod.rs` Z. 495). Der erste Tick nimmt `last_position` mit `take()` heraus. Jeder weitere Tick findet `None` und kehrt zurück, ohne `KillTimer`. Der Timer läuft also, bis die Maus das Icon wieder berührt. 0.27 stoppt ihn, sobald Maus oder Icon nicht mehr gefunden werden. Die Tick-Nachrichten laufen durch die Message-Pump von winit auf dem Haupt-Thread. Ob eframe dabei neu zeichnet, ist nicht geprüft; die Aufwachungen kosten in jedem Fall CPU im Leerlauf.

**Betrifft die App nicht:**
- `TrayIcon::show_menu` hielt einen `RefCell`-Borrow, solange das Menü offen war ([tray-icon #402](https://github.com/tauri-apps/tray-icon/pull/402)). Die App ruft `show_menu` nicht auf. Das Tray-Menü öffnet `tray-icon` selbst im Fensterprozess (`show_tray_menu` bei `WM_LBUTTONUP`/`WM_RBUTTONUP`), das war nicht betroffen. Außerdem steht die Event-Loop bei offenem Menü, `set_tooltip` wird dann nicht gerufen.
- `Icon::from_path`/`from_resource` nehmen jetzt die kleine Systemicon-Größe ([tray-icon #395](https://github.com/tauri-apps/tray-icon/pull/395)). Die App nutzt `from_rgba` mit eigener Größe (`plattform::tray_icon_groesse`).
- `muda`: `Icon::from_rgba` lehnt Breite oder Höhe 0 ab ([muda #447](https://github.com/tauri-apps/muda/pull/447)). Das ist das Menü-Icon von `muda`, die App nutzt keine Menü-Icons.
- `muda`: Menüleisten-Icons im Dunkelmodus unter Windows ([muda #434](https://github.com/tauri-apps/muda/pull/434)). Nur Menüleiste, die App hat keine.
- `once_cell` durch `std::sync::LazyLock`/`OnceLock` ersetzt ([tray-icon #387](https://github.com/tauri-apps/tray-icon/pull/387)). Rein intern.
- Alles zu Linux (AppIndicator, KSNI, `TrayIconStatus`, gtk 0.19, tao 0.38) und macOS (Control-Klick, Retina-Skalierung).

**Neue Möglichkeiten:** Keine, die die App braucht. Popup-Menüs bleiben hell, eine Balloon-/Toast-API gibt es weiter nicht.

## Verträglichkeit mit eframe/winit 0.37

`tray-icon`/`muda` hängen unter Windows nicht von winit ab, nur von `windows-sys` 0.61, `crossbeam-channel`, `dpi`, `keyboard-types`, `thiserror` (`cargo tree -p tray-icon -e normal --target x86_64-pc-windows-msvc`, gleich für alt und neu). Die neue tao-Version 0.38 betrifft nur Beispiele und Linux. Das Zusammenspiel (verstecktes Fenster, Nachrichten aus der winit-Pump) ist unverändert.

## Probelauf

In einem git-Worktree (`HEAD` = `6b1c99c`, Version 1.0.0), danach entfernt.

| Schritt | Ergebnis |
|---|---|
| `Cargo.toml`: `tray-icon = "0.27"`, `cargo update -p tray-icon` | muda 0.21.2 → 0.22.0, tray-icon 0.26.1 → 0.27.0 |
| `cargo build --release` ohne Codeänderung | Fehler E0308 in `src/tray.rs:86`: erwartet `Arc<dyn Fn(MenuEvent) + Send + Sync>` |
| mit `Arc::new` | Build ohne Warnung, `cargo clippy --release` ohne Befund |
| `cargo test --release` | 99 + 1 Tests bestanden |
| `cargo tree -d -e normal --target x86_64-pc-windows-msvc` | identisch zu v1: `miniz_oxide` 0.8/0.9, `windows-sys` 0.52/0.61 |
| `Cargo.lock` | nur Versionen von `muda`/`tray-icon`, `once_cell` aus den Abhängigkeiten von `tray-icon` gestrichen |
| Exe-Größe (Release, LTO, strip) | 6 484 992 → **6 482 944 B** (−2 048 B) |

Nicht geprüft: Verhalten am echten Tray (Klick, Tooltip, Explorer-Neustart) und CPU-Last nach dem Überfahren des Icons. Beides gehört in die Prüfliste des Update-Schritts.

## Nötige Änderungen

**`Cargo.toml`:** `tray-icon = { version = "0.27", default-features = false }`.

**`src/tray.rs`:** `use std::sync::Arc;` und `Arc::new(…)` um den Closure von `MenuEvent::set_event_handler` (siehe oben).

**SPEC.md 2.2:**
- Tabelle: `tray-icon` `0.27`, `muda` `0.22`.
- Hinweis „`tray-icon` 0.27 / `muda` 0.22 … eigener Schritt nach v1“ ersetzen, z. B. „Geprüft mit 0.27 / 0.22 am …; `MenuEvent::set_event_handler` nimmt `Arc`.“
- Optional: Mindest-Rust-Version 1.92 nennen, falls die SPEC künftig eine führt.

**SPEC.md sonst:** Die Stellen zum gemeinsamen Menü und zur Event-Anbindung (Handler → Kanal + `request_repaint`) bleiben inhaltlich richtig.

## Quellen

- tray-icon CHANGELOG: https://github.com/tauri-apps/tray-icon/blob/dev/CHANGELOG.md (Abschnitt 0.27.0)
- muda CHANGELOG: https://github.com/tauri-apps/muda/blob/dev/CHANGELOG.md (Abschnitt 0.22.0)
- muda PR #438 (Event-Handler als `Arc`): https://github.com/tauri-apps/muda/pull/438
- tray-icon PR #393 (Hover-Timer): https://github.com/tauri-apps/tray-icon/pull/393
- tray-icon PR #402 (`show_menu`-Borrow): https://github.com/tauri-apps/tray-icon/pull/402
- tray-icon PR #391, #395, #387; muda PR #434, #447 (siehe Links oben)
- crates.io: https://crates.io/crates/tray-icon/0.27.0, https://crates.io/crates/muda/0.22.0
- docs.rs: https://docs.rs/muda/0.22.0/muda/struct.MenuEvent.html, https://docs.rs/tray-icon/0.27.0/tray_icon/
- Quelltext der Crates aus dem Cargo-Registry-Cache: `muda-0.22.0/src/menu_event.rs`, `tray-icon-0.27.0/src/platform_impl/windows/mod.rs`, `tray-icon-0.27.0/src/lib.rs`, je verglichen mit 0.21.2/0.26.1.
