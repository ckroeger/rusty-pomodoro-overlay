//! Das Einstellungsfenster (SPEC 8.5): ein immediate Viewport, nur solange es offen ist.
//! Kein eigener Zwischenstand: Es zeigt bei jedem Zeichnen den aktuellen Stand und meldet
//! jede Änderung sofort als Aktion. Ausnahmen sind ein ungültiger Name und die Kopierzeile im
//! Theme-Editor (SPEC 7.7); sie leben nur im Fenster.

use eframe::egui::{self, Color32, DragValue, ViewportBuilder, ViewportCommand, ViewportId};

use crate::einstellungsdatei::{Aenderung, Einstellungen};
use crate::theme::{self, Farbe, Feld, Namensproblem, Schrift, Theme, Themeeintrag, Warnung, Wert};

const TITEL: &str = "Rusty Pomodoro Overlay – Einstellungen";
const BREITE: f32 = 400.0;
/// Höhe beim Öffnen, bis der Inhalt einmal gemessen ist (*Richtwert*)
const START_HOEHE: f32 = 640.0;
const WARNFARBE: Color32 = Color32::from_rgb(0xE0, 0x80, 0x20);

/// Was im Fenster ausgelöst wurde; die Schale führt es im nächsten `logic` aus.
#[derive(Debug, Clone, PartialEq)]
pub enum Fensteraktion {
    Aendern(Aenderung),
    Autostart(bool),
    DateiOeffnen,
    ThemeOrdnerOeffnen,
    /// ein Feld des aktiven eigenen Themes ändern (`None` entfernt es)
    ThemeAendern(Feld, Option<Wert>),
    /// das aktive Theme unter diesem Namen kopieren und die Kopie aktiv machen
    ThemeKopieren(String),
    BildWaehlen,
    /// eine Seite der Projektseite im Standardbrowser öffnen (SPEC 8.5)
    LinkOeffnen(&'static str),
}

/// Startseite der Projektseite auf Deutsch (SPEC 14.5).
const PROJEKTSEITE: &str = "https://ckroeger.github.io/rusty-pomodoro-overlay/de/";
/// Theme-Tutorial auf Deutsch.
const ANLEITUNG: &str = "https://ckroeger.github.io/rusty-pomodoro-overlay/de/themes/tutorial/";

/// Was der Theme-Editor anzeigt (SPEC 7.7).
pub struct Editor<'a> {
    /// Schlüssel des tatsächlich verwendeten Themes
    pub schluessel: &'a str,
    /// der wirksame Stand, auch Geerbtes
    pub theme: &'a Theme,
    /// *Dunkel*, *Hell* oder der Rückfall auf *Dunkel*: nicht änderbar
    pub eingebaut: bool,
    pub warnungen: &'a [Warnung],
    pub bild_fehlt: bool,
    pub tray_darstellbar: bool,
    /// alle eigenen Themes, auch kaputte, für die Namensprüfung
    pub alle: &'a [Themeeintrag],
    /// Schreib- oder Kopierfehler
    pub fehler: Option<&'a str>,
}

/// Was das Fenster anzeigt.
pub struct Formular<'a> {
    pub einstellungen: &'a Einstellungen,
    /// fertige Texte, eine Zeile je Fehler
    pub fehler: &'a [String],
    /// wählbare Themes: (Schlüssel, Name) in Menüreihenfolge
    pub themes: &'a [(String, String)],
    pub editor: Editor<'a>,
    pub autostart: bool,
    /// `GL_RENDERER`
    pub grafik: &'a str,
}

#[derive(Default)]
struct Entwuerfe {
    /// Name in der Kopierzeile; `Some`, solange sie sichtbar ist
    kopie: Option<String>,
    /// ein Name, der nicht gilt (leer oder vergeben), mit dem Schlüssel seines Themes
    name: Option<(String, String)>,
}

#[derive(Default)]
pub struct Einstellungsfenster {
    offen: bool,
    nach_vorn: bool,
    zentrieren: bool,
    /// gemessene Höhe des Inhalts; die Breite bleibt fest
    hoehe: Option<f32>,
    entwuerfe: Entwuerfe,
}

impl Einstellungsfenster {
    /// Öffnet das Fenster oder holt das offene nach vorn.
    pub fn oeffnen(&mut self) {
        if self.offen {
            self.nach_vorn = true;
        } else {
            self.offen = true;
            self.zentrieren = true;
        }
    }

    pub fn ist_offen(&self) -> bool {
        self.offen
    }

    /// Zeichnet das Fenster, wenn es offen ist. Aus `App::ui` aufzurufen.
    pub fn zeigen(&mut self, ctx: &egui::Context, formular: &Formular) -> Vec<Fensteraktion> {
        if !self.offen {
            return Vec::new();
        }
        let hoehe = self.hoehe.unwrap_or(START_HOEHE);
        let builder = ViewportBuilder::default()
            .with_title(TITEL)
            .with_inner_size([BREITE, hoehe])
            .with_resizable(false)
            .with_maximize_button(false);
        let mut aktionen = Vec::new();
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("einstellungen"),
            builder,
            |ui, _klasse| {
                let ctx = ui.ctx().clone();
                let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
                let rahmen = egui::Frame::central_panel(ui.style());
                let rand = rahmen.total_margin().sum().y;
                egui::CentralPanel::default().frame(rahmen).show(ui, |ui| {
                    inhalt(ui, formular, &mut self.entwuerfe, &mut aktionen);
                    let gebraucht = (ui.min_rect().height() + rand).ceil();
                    if self.hoehe.is_none_or(|h| (h - gebraucht).abs() > 0.5) {
                        self.hoehe = Some(gebraucht);
                        ctx.request_repaint();
                    }
                });
                let schliessen = ctx.input(|i| i.viewport().close_requested());
                // Esc blendet zuerst die Kopierzeile aus, dann schließt es das Fenster
                let esc_schliesst = esc && self.entwuerfe.kopie.take().is_none();
                if schliessen || esc_schliesst {
                    self.offen = false;
                    self.hoehe = None;
                    // ein ungültiger Name wird beim Schließen verworfen
                    self.entwuerfe = Entwuerfe::default();
                }
                if self.zentrieren
                    && self.hoehe.is_some()
                    && let Some(befehl) = ViewportCommand::center_on_screen(&ctx)
                {
                    ctx.send_viewport_cmd(befehl);
                    self.zentrieren = false;
                }
                if std::mem::take(&mut self.nach_vorn) {
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
            },
        );
        aktionen
    }
}

fn inhalt(
    ui: &mut egui::Ui,
    f: &Formular,
    entwuerfe: &mut Entwuerfe,
    aktionen: &mut Vec<Fensteraktion>,
) {
    let e = f.einstellungen;

    if !f.fehler.is_empty() {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            for fehler in f.fehler {
                ui.colored_label(WARNFARBE, format!("⚠ {fehler}"));
            }
        });
        ui.add_space(6.0);
    }

    let mut aendern = |a: Aenderung| aktionen.push(Fensteraktion::Aendern(a));
    ui.heading("Ablauf");
    egui::Grid::new("ablauf").num_columns(2).show(ui, |ui| {
        let mut minuten = |ui: &mut egui::Ui, text: &str, wert: u8, neu: fn(u8) -> Aenderung| {
            ui.label(text);
            let mut v = wert;
            ui.horizontal(|ui| {
                ui.add(DragValue::new(&mut v).range(1..=180));
                ui.label("min");
            });
            ui.end_row();
            if v != wert {
                aendern(neu(v));
            }
        };
        minuten(ui, "Fokusphase", e.fokus_minuten, Aenderung::FokusMinuten);
        minuten(
            ui,
            "Kurze Pause",
            e.kurze_pause_minuten,
            Aenderung::KurzePauseMinuten,
        );
        minuten(
            ui,
            "Lange Pause",
            e.lange_pause_minuten,
            Aenderung::LangePauseMinuten,
        );
        ui.label("Fokusphasen pro Zyklus");
        let mut n = e.fokusphasen_pro_zyklus;
        ui.add(DragValue::new(&mut n).range(1..=12));
        ui.end_row();
        if n != e.fokusphasen_pro_zyklus {
            aendern(Aenderung::FokusphasenProZyklus(n));
        }
    });
    schalter(
        ui,
        "Pause automatisch starten",
        e.pause_automatisch_starten,
        |v| {
            aendern(Aenderung::PauseAutomatischStarten(v));
        },
    );
    schalter(
        ui,
        "Fokus automatisch starten",
        e.fokus_automatisch_starten,
        |v| {
            aendern(Aenderung::FokusAutomatischStarten(v));
        },
    );

    ui.add_space(8.0);
    ui.heading("Hinweis");
    schalter(ui, "Ton", e.ton, |v| aendern(Aenderung::Ton(v)));
    schalter(ui, "Signal im Overlay", e.signal_im_overlay, |v| {
        aendern(Aenderung::SignalImOverlay(v));
    });
    schalter(
        ui,
        "Overlay bei Phasenwechsel einblenden",
        e.overlay_bei_phasenwechsel_einblenden,
        |v| aendern(Aenderung::OverlayBeiPhasenwechselEinblenden(v)),
    );

    ui.add_space(8.0);
    ui.heading("Aussehen");
    aussehen(ui, f, entwuerfe, aktionen);

    ui.add_space(8.0);
    ui.heading("System");
    let mut autostart = f.autostart;
    if ui.checkbox(&mut autostart, "Mit Windows starten").changed() {
        aktionen.push(Fensteraktion::Autostart(autostart));
    }

    ui.separator();
    ui.horizontal(|ui| {
        if ui.button("Datei öffnen").clicked() {
            aktionen.push(Fensteraktion::DateiOeffnen);
        }
        if ui.button("Theme-Ordner öffnen").clicked() {
            aktionen.push(Fensteraktion::ThemeOrdnerOeffnen);
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(format!(
            "Grafik: {} · Version {} ·",
            f.grafik,
            env!("CARGO_PKG_VERSION")
        ));
        if ui.link("Projektseite").clicked() {
            aktionen.push(Fensteraktion::LinkOeffnen(PROJEKTSEITE));
        }
    });
}

/// Theme-Auswahl, Kopierzeile und Theme-Editor (SPEC 7.7).
fn aussehen(
    ui: &mut egui::Ui,
    f: &Formular,
    entwuerfe: &mut Entwuerfe,
    aktionen: &mut Vec<Fensteraktion>,
) {
    let e = f.einstellungen;
    let ed = &f.editor;
    ui.horizontal(|ui| {
        ui.label("Theme");
        let aktuell = f
            .themes
            .iter()
            .find(|(s, _)| *s == e.theme)
            .map_or(e.theme.as_str(), |(_, n)| n.as_str());
        egui::ComboBox::from_id_salt("theme")
            .selected_text(aktuell)
            .show_ui(ui, |ui| {
                for (schluessel, name) in f.themes {
                    if ui.selectable_label(*schluessel == e.theme, name).clicked()
                        && *schluessel != e.theme
                    {
                        aktionen.push(Fensteraktion::Aendern(Aenderung::Theme(schluessel.clone())));
                        entwuerfe.kopie = None;
                    }
                }
            });
        if ui.button("Als eigenes Theme kopieren").clicked() && entwuerfe.kopie.is_none() {
            entwuerfe.kopie = Some(format!("{} Kopie", ed.theme.name));
        }
    });

    if let Some(name) = &mut entwuerfe.kopie {
        let problem = theme::name_pruefen(name, None, ed.alle);
        let mut anlegen = false;
        let mut abbrechen = false;
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.add(egui::TextEdit::singleline(name).desired_width(170.0));
            anlegen = ui
                .add_enabled(problem.is_none(), egui::Button::new("Anlegen"))
                .clicked();
            abbrechen = ui.button("Abbrechen").clicked();
        });
        if problem.is_some() {
            ui.colored_label(WARNFARBE, "⚠ Name schon vergeben");
        }
        if anlegen {
            aktionen.push(Fensteraktion::ThemeKopieren(name.trim().to_owned()));
        }
        if anlegen || abbrechen {
            entwuerfe.kopie = None;
        }
    }

    if ed.eingebaut {
        ui.label("Eingebautes Theme – nicht änderbar");
    }
    if entwuerfe
        .name
        .as_ref()
        .is_some_and(|(s, _)| s != ed.schluessel)
    {
        entwuerfe.name = None;
    }
    ui.add_enabled_ui(!ed.eingebaut, |ui| {
        felder(ui, ed, entwuerfe, aktionen);
    });
    if let Some(fehler) = ed.fehler {
        ui.colored_label(WARNFARBE, format!("⚠ {fehler}"));
    }
    if ui.link("Anleitung: eigenes Theme erstellen").clicked() {
        aktionen.push(Fensteraktion::LinkOeffnen(ANLEITUNG));
    }
}

fn felder(
    ui: &mut egui::Ui,
    ed: &Editor,
    entwuerfe: &mut Entwuerfe,
    aktionen: &mut Vec<Fensteraktion>,
) {
    let t = ed.theme;
    let mut setzen_bild_waehlen = false;
    let mut setzen = |feld: Feld, wert: Option<Wert>| {
        aktionen.push(Fensteraktion::ThemeAendern(feld, wert));
    };
    egui::Grid::new("theme-editor")
        .num_columns(2)
        .show(ui, |ui| {
            // Name: ein ungültiger Entwurf gilt nicht und wird nicht gespeichert
            ui.label("Name");
            ui.vertical(|ui| {
                let mut text = entwuerfe
                    .name
                    .as_ref()
                    .map_or_else(|| t.name.clone(), |(_, n)| n.clone());
                if ui.text_edit_singleline(&mut text).changed() {
                    match theme::name_pruefen(&text, Some(ed.schluessel), ed.alle) {
                        None => {
                            entwuerfe.name = None;
                            setzen(Feld::Name, Some(Wert::Text(text.trim().to_owned())));
                        }
                        Some(_) => entwuerfe.name = Some((ed.schluessel.to_owned(), text)),
                    }
                }
                if let Some((_, entwurf)) = &entwuerfe.name {
                    let grund = match theme::name_pruefen(entwurf, Some(ed.schluessel), ed.alle) {
                        Some(Namensproblem::Fehlt) => "Name fehlt",
                        _ => "Name schon vergeben",
                    };
                    ui.colored_label(WARNFARBE, format!("⚠ {grund}"));
                }
                warnungen(ui, ed, Feld::Name);
            });
            ui.end_row();

            ui.label("Schrift");
            ui.vertical(|ui| {
                let namen = [
                    (Schrift::Ubuntu, "Ubuntu"),
                    (Schrift::Inter, "Inter"),
                    (Schrift::JetbrainsMono, "JetBrains Mono"),
                ];
                let aktuell = namen
                    .iter()
                    .find(|(s, _)| *s == t.schrift)
                    .map_or("", |(_, n)| n);
                egui::ComboBox::from_id_salt("schrift")
                    .selected_text(aktuell)
                    .show_ui(ui, |ui| {
                        for (schrift, name) in namen {
                            if ui.selectable_label(schrift == t.schrift, name).clicked()
                                && schrift != t.schrift
                            {
                                setzen(Feld::Schrift, Some(Wert::Schrift(schrift)));
                            }
                        }
                    });
                warnungen(ui, ed, Feld::Schrift);
            });
            ui.end_row();

            let c = &t.farben;
            for (text, feld, farbe) in [
                ("Fokus", Feld::Fokus, c.fokus),
                ("Kurze Pause", Feld::KurzePause, c.kurze_pause),
                ("Lange Pause", Feld::LangePause, c.lange_pause),
                ("Hintergrund", Feld::Hintergrund, c.hintergrund),
            ] {
                farbzeile(ui, ed, text, feld, farbe, &mut setzen);
            }

            ui.label("Deckkraft");
            let alt = theme::alpha_zu_deckkraft(c.hintergrund.a);
            let mut prozent = alt;
            ui.add(egui::Slider::new(&mut prozent, 0..=100).suffix(" %"));
            if prozent != alt {
                let neu = Farbe {
                    a: theme::deckkraft_zu_alpha(prozent),
                    ..c.hintergrund
                };
                setzen(Feld::Hintergrund, Some(Wert::Farbe(neu)));
            }
            ui.end_row();

            for (text, feld, farbe) in [
                ("Vordergrund", Feld::Vordergrund, c.vordergrund),
                ("Gedämpft", Feld::Gedaempft, c.gedaempft),
            ] {
                farbzeile(ui, ed, text, feld, farbe, &mut setzen);
            }

            ui.label("Bild");
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    if ui.button("Bild wählen …").clicked() {
                        setzen_bild_waehlen = true;
                    }
                    if let Some(bild) = &t.bild {
                        let name = bild
                            .file_name()
                            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                        ui.label(if ed.bild_fehlt {
                            "(Bild fehlt)".into()
                        } else {
                            name
                        });
                        if ui.small_button("✕").clicked() {
                            setzen(Feld::Bild, None);
                        }
                    }
                });
                warnungen(ui, ed, Feld::Bild);
            });
            ui.end_row();

            ui.label("Tray-Zeichen");
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let alt = t.tray_zeichen.clone().unwrap_or_default();
                    let mut text = alt.clone();
                    ui.add(egui::TextEdit::singleline(&mut text).desired_width(40.0));
                    if text != alt {
                        let wert = (!text.is_empty()).then_some(Wert::Text(text));
                        setzen(Feld::TrayZeichen, wert);
                    }
                    if t.tray_zeichen.is_some() && ui.small_button("✕").clicked() {
                        setzen(Feld::TrayZeichen, None);
                    }
                });
                if t.tray_zeichen.is_some() && !ed.tray_darstellbar {
                    ui.colored_label(WARNFARBE, "⚠ nicht darstellbar, Kreis wird verwendet");
                }
                warnungen(ui, ed, Feld::TrayZeichen);
            });
            ui.end_row();
        });
    if setzen_bild_waehlen {
        aktionen.push(Fensteraktion::BildWaehlen);
    }
}

/// Farbknopf ohne Alpha mit dem Hex-Wert daneben; beim Hintergrund bleibt die Deckkraft.
fn farbzeile(
    ui: &mut egui::Ui,
    ed: &Editor,
    text: &str,
    feld: Feld,
    farbe: Farbe,
    setzen: &mut impl FnMut(Feld, Option<Wert>),
) {
    ui.label(text);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            let mut rgb = [farbe.r, farbe.g, farbe.b];
            if ui.color_edit_button_srgb(&mut rgb).changed() {
                let [r, g, b] = rgb;
                setzen(feld, Some(Wert::Farbe(Farbe { r, g, b, ..farbe })));
            }
            ui.monospace(format!("#{:02X}{:02X}{:02X}", farbe.r, farbe.g, farbe.b));
        });
        warnungen(ui, ed, feld);
    });
    ui.end_row();
}

/// ⚠ mit Grund für einen ungültigen Wert in der Datei.
fn warnungen(ui: &mut egui::Ui, ed: &Editor, feld: Feld) {
    for w in ed
        .warnungen
        .iter()
        .filter(|w| w.feld() == feld.schluessel())
    {
        if matches!(w, Warnung::Ungueltig { .. }) {
            ui.colored_label(WARNFARBE, format!("⚠ {}", w.text()));
        }
    }
}

fn schalter(ui: &mut egui::Ui, text: &str, wert: bool, mut neu: impl FnMut(bool)) {
    let mut v = wert;
    if ui.checkbox(&mut v, text).changed() {
        neu(v);
    }
}
