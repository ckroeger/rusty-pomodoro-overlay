---
title: Was ändert sich mit tray-icon 0.27 / muda 0.22?
labels: [wayfinder:research]
status: closed
assignee: ckr
blocked_by: []
---

# Was ändert sich mit tray-icon 0.27 / muda 0.22?

## Question

Was ändert sich beim Update von `tray-icon` 0.26 / `muda` 0.21 auf `tray-icon` 0.27 / `muda` 0.22 für diese App? Welche Breaking Changes betreffen die genutzte API (`TrayIconBuilder`, `with_menu`, `with_menu_on_left_click`, `set_tooltip`, `set_icon`, `TrayIconEvent`/`MenuEvent::set_event_handler`, `show_context_menu_for_hwnd`, `CheckMenuItem`, `Submenu`, `set_text`/`set_enabled`/`set_checked`)? Ändern sich Abhängigkeiten (doppelte Crates in `cargo tree -d`, Binärgröße), die nötige Rust-Version oder die Verträglichkeit mit `eframe`/`winit` 0.37? Gibt es Fehlerbehebungen oder neue Möglichkeiten, die für die App nützlich sind? Ergebnis: Liste der nötigen Änderungen an `src/tray.rs` und der SPEC, Empfehlung, ob das Update ohne eigene Entscheidung gemacht werden kann.

## Kontext

- Warum v1 bei 0.26/0.21 blieb: [SPEC.md](../../../../SPEC.md) Abschnitt 2.2.
- Aus der ersten Karte: [Crates für Tray-Icon und gemeinsames Menü](../../pomodoro-overlay-spec/tickets/11-tray-und-menue-crates.md).
- Code: `src/tray.rs`, `src/app.rs`, `Cargo.toml`.

## Resolution

**Update ohne eigene Entscheidung möglich.** Eine Codezeile ändert sich: `MenuEvent::set_event_handler` nimmt jetzt `Option<Arc<dyn Fn(MenuEvent) + Send + Sync>>`, in `src/tray.rs` den Closure in `Arc::new(…)` packen. Alle anderen genutzten APIs sind unverändert.
- Probelauf im Worktree: Build, Clippy und alle Tests grün. `cargo tree -d` wie v1. Exe 2 048 B kleiner (6 482 944 B).
- Mindest-Rust-Version steigt auf 1.92 (lokal 1.100).
- Nützlicher Fix: Unter Windows lief nach dem Überfahren des Tray-Icons ein 15-ms-Timer dauerhaft weiter und weckte den Haupt-Thread. 0.27 stoppt ihn.
- SPEC 2.2: Versionen auf 0.27 / 0.22, Hinweis zum Update ersetzen.
- Nicht geprüft: Verhalten am echten Tray und CPU-Last nach Hover. Gehört in die Prüfliste des Update-Schritts.

Details: [Recherche](../research/02-tray-icon-muda-update.md)
