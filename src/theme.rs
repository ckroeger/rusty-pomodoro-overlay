//! Themes lesen (SPEC 7). Rein: bekommt Text und Pfad, liest selbst keine Dateien.

use std::path::{Path, PathBuf};

use toml_edit::DocumentMut;

/// Farbe ohne vormultipliziertes Alpha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Farbe {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Farbe {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schrift {
    Ubuntu,
    Inter,
    JetbrainsMono,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Farben {
    pub fokus: Farbe,
    pub kurze_pause: Farbe,
    pub lange_pause: Farbe,
    pub hintergrund: Farbe,
    pub vordergrund: Farbe,
    pub gedaempft: Farbe,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    pub name: String,
    pub schrift: Schrift,
    pub farben: Farben,
    /// absoluter Pfad, aufgelöst relativ zur Theme-Datei
    pub bild: Option<PathBuf>,
    /// Rohtext; ob er darstellbar ist, entscheidet `grafik`
    pub tray_zeichen: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warnung {
    /// falscher Typ oder Wert; es gilt der Wert aus *Dunkel*
    Ungueltig {
        feld: String,
        /// der Wert, wie er in der Datei steht
        wert: String,
        /// z. B. „keine Farbe“
        erwartet: &'static str,
    },
    Unbekannt(String),
}

impl Warnung {
    pub fn feld(&self) -> &str {
        match self {
            Warnung::Ungueltig { feld, .. } | Warnung::Unbekannt(feld) => feld,
        }
    }

    /// Text fürs ⚠ im Theme-Editor, z. B. `fokus: "#GGG" ist keine Farbe` (SPEC 7.7).
    pub fn text(&self) -> String {
        match self {
            Warnung::Ungueltig {
                feld,
                wert,
                erwartet,
            } => format!("{feld}: {wert} ist {erwartet}"),
            Warnung::Unbekannt(feld) => format!("unbekanntes Feld {feld}"),
        }
    }
}

/// Die Datei ist kein gültiges TOML.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fehler {
    /// 1-basiert
    pub zeile: usize,
}

pub fn dunkel() -> Theme {
    Theme {
        name: "Dunkel".into(),
        schrift: Schrift::Ubuntu,
        farben: Farben {
            fokus: Farbe::rgb(0xE5, 0x53, 0x4B),
            kurze_pause: Farbe::rgb(0x4C, 0xAF, 0x50),
            lange_pause: Farbe::rgb(0x42, 0xA5, 0xF5),
            hintergrund: Farbe::rgba(0x1E, 0x1E, 0x1E, 0xD9),
            vordergrund: Farbe::rgb(0xF0, 0xF0, 0xF0),
            gedaempft: Farbe::rgb(0x5A, 0x5A, 0x5A),
        },
        bild: None,
        tray_zeichen: None,
    }
}

pub fn hell() -> Theme {
    Theme {
        name: "Hell".into(),
        schrift: Schrift::Ubuntu,
        farben: Farben {
            fokus: Farbe::rgb(0xC6, 0x28, 0x28),
            kurze_pause: Farbe::rgb(0x2E, 0x7D, 0x32),
            lange_pause: Farbe::rgb(0x15, 0x65, 0xC0),
            hintergrund: Farbe::rgba(0xF5, 0xF5, 0xF5, 0xE6),
            vordergrund: Farbe::rgb(0x20, 0x20, 0x20),
            gedaempft: Farbe::rgb(0xB0, 0xB0, 0xB0),
        },
        bild: None,
        tray_zeichen: None,
    }
}

/// Die eingebauten Themes mit ihrem Schlüssel, in Menüreihenfolge.
pub fn eingebaute() -> [(&'static str, Theme); 2] {
    [("dunkel", dunkel()), ("hell", hell())]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Themezustand {
    Gueltig,
    Syntaxfehler {
        zeile: usize,
    },
    /// Dateiname `dunkel` oder `hell`
    Reserviert,
}

/// Ein eigenes Theme, wie es im Menü erscheint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Themeeintrag {
    /// Dateiname ohne Endung
    pub schluessel: String,
    pub name: String,
    pub zustand: Themezustand,
    /// setzt die Schale, wenn das Bild fehlt oder sich nicht dekodieren lässt
    pub bild_fehlt: bool,
}

/// Ordnet die gelesenen Theme-Dateien (Dateiname ohne Endung, Ergebnis von [`lesen`])
/// fürs Menü: alphabetisch nach Name, reservierte und kaputte markiert.
pub fn themeliste(dateien: Vec<(String, Result<Theme, Fehler>)>) -> Vec<Themeeintrag> {
    let mut liste: Vec<_> = dateien
        .into_iter()
        .map(|(schluessel, ergebnis)| {
            let reserviert = eingebaute()
                .iter()
                .any(|(s, _)| s.eq_ignore_ascii_case(&schluessel));
            let (name, zustand) = match ergebnis {
                Ok(theme) if reserviert => (theme.name, Themezustand::Reserviert),
                Ok(theme) => (theme.name, Themezustand::Gueltig),
                Err(Fehler { zeile }) => (schluessel.clone(), Themezustand::Syntaxfehler { zeile }),
            };
            Themeeintrag {
                schluessel,
                name,
                zustand,
                bild_fehlt: false,
            }
        })
        .collect();
    liste.sort_by_key(|e| e.name.to_lowercase());
    liste
}

/// Liest eine Theme-Datei. Fehlendes und Ungültiges kommt von *Dunkel*.
pub fn lesen(text: &str, datei: &Path) -> Result<(Theme, Vec<Warnung>), Fehler> {
    let dokument: DocumentMut = text.parse().map_err(|e| Fehler {
        zeile: fehlerzeile(text, &e),
    })?;
    let mut theme = dunkel();
    theme.name = datei
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut warnungen = Vec::new();
    let ordner = datei.parent().unwrap_or(Path::new(""));
    for (schluessel, wert) in dokument.iter() {
        if !Feld::ALLE.iter().any(|f| f.schluessel() == schluessel) {
            warnungen.push(Warnung::Unbekannt(schluessel.to_owned()));
            continue;
        }
        let text = wert.as_str();
        let farbe = text.and_then(farbe_lesen);
        let f = &mut theme.farben;
        let gueltig = match schluessel {
            "name" => text.map(|t| theme.name = t.to_owned()),
            "schrift" => text.and_then(schrift_lesen).map(|s| theme.schrift = s),
            "bild" => text.map(|t| theme.bild = Some(ordner.join(t))),
            "tray_zeichen" => text.map(|t| theme.tray_zeichen = Some(t.to_owned())),
            "hintergrund" => farbe.map(|c| f.hintergrund = c),
            "fokus" => deckend(farbe).map(|c| f.fokus = c),
            "kurze_pause" => deckend(farbe).map(|c| f.kurze_pause = c),
            "lange_pause" => deckend(farbe).map(|c| f.lange_pause = c),
            "vordergrund" => deckend(farbe).map(|c| f.vordergrund = c),
            "gedaempft" => deckend(farbe).map(|c| f.gedaempft = c),
            _ => unreachable!("{schluessel} steht in Feld::ALLE, aber nicht hier"),
        };
        if gueltig.is_none() {
            let erwartet = match schluessel {
                "schrift" if text.is_some() => "keine Schrift",
                "name" | "schrift" | "bild" | "tray_zeichen" => "kein Text",
                _ => "keine Farbe",
            };
            warnungen.push(Warnung::Ungueltig {
                feld: schluessel.to_owned(),
                wert: wert.as_value().map_or_else(
                    || wert.to_string().trim().to_owned(),
                    |v| v.clone().decorated("", "").to_string(),
                ),
                erwartet,
            });
        }
    }
    Ok((theme, warnungen))
}

/// Der Schlüssel (Dateiname ohne `.toml`) einer Kopie aus ihrem Namen (SPEC 7.7):
/// Kleinbuchstaben, Umlaute ausgeschrieben, alles andere außer `a–z`/`0–9` wird `-`.
pub fn schluessel_aus_name(name: &str) -> String {
    let mut schluessel = String::new();
    for zeichen in name.chars().flat_map(char::to_lowercase) {
        let ersatz = match zeichen {
            'ä' => "ae",
            'ö' => "oe",
            'ü' => "ue",
            'ß' => "ss",
            'a'..='z' | '0'..='9' => {
                schluessel.push(zeichen);
                continue;
            }
            _ => "-",
        };
        if !(ersatz == "-" && schluessel.ends_with('-')) {
            schluessel.push_str(ersatz);
        }
    }
    let schluessel = schluessel.trim_matches('-');
    if schluessel.is_empty() {
        "theme".to_owned()
    } else {
        schluessel.to_owned()
    }
}

/// Ein Feld eines Themes (SPEC 7.1), wie der Theme-Editor es ändert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feld {
    Name,
    Schrift,
    Fokus,
    KurzePause,
    LangePause,
    Hintergrund,
    Vordergrund,
    Gedaempft,
    Bild,
    TrayZeichen,
}

impl Feld {
    /// Alle Felder in der Reihenfolge von SPEC 7.1.
    pub const ALLE: [Feld; 10] = [
        Feld::Name,
        Feld::Schrift,
        Feld::Fokus,
        Feld::KurzePause,
        Feld::LangePause,
        Feld::Hintergrund,
        Feld::Vordergrund,
        Feld::Gedaempft,
        Feld::Bild,
        Feld::TrayZeichen,
    ];

    pub fn schluessel(self) -> &'static str {
        match self {
            Feld::Name => "name",
            Feld::Schrift => "schrift",
            Feld::Fokus => "fokus",
            Feld::KurzePause => "kurze_pause",
            Feld::LangePause => "lange_pause",
            Feld::Hintergrund => "hintergrund",
            Feld::Vordergrund => "vordergrund",
            Feld::Gedaempft => "gedaempft",
            Feld::Bild => "bild",
            Feld::TrayZeichen => "tray_zeichen",
        }
    }
}

/// Ein neuer Wert für ein [`Feld`]: Farben für die Farbfelder, die Schrift für `schrift`,
/// Text für `name`, `bild` (Dateiname relativ zur Theme-Datei) und `tray_zeichen`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wert {
    Text(String),
    Farbe(Farbe),
    Schrift(Schrift),
}

impl Wert {
    /// Wie der Wert in die Datei kommt: `hintergrund` als `#RRGGBBAA`, die anderen Farben
    /// als `#RRGGBB`, Hex in Großbuchstaben.
    fn als_toml(&self, feld: Feld) -> toml_edit::Value {
        match self {
            Wert::Text(t) => t.as_str().into(),
            Wert::Schrift(s) => schrift_schluessel(*s).into(),
            Wert::Farbe(f) if feld == Feld::Hintergrund => {
                format!("#{:02X}{:02X}{:02X}{:02X}", f.r, f.g, f.b, f.a).into()
            }
            Wert::Farbe(f) => format!("#{:02X}{:02X}{:02X}", f.r, f.g, f.b).into(),
        }
    }
}

pub fn schrift_schluessel(schrift: Schrift) -> &'static str {
    match schrift {
        Schrift::Ubuntu => "ubuntu",
        Schrift::Inter => "inter",
        Schrift::JetbrainsMono => "jetbrains_mono",
    }
}

/// Setzt ein Feld im Text einer Theme-Datei (`None` löscht es). Kommentare, Reihenfolge und
/// Formatierung bleiben. `Err` bei einem Syntaxfehler: In eine kaputte Datei wird nie geschrieben.
pub fn feld_setzen(text: &str, feld: Feld, wert: Option<Wert>) -> Result<String, Fehler> {
    let mut dokument: DocumentMut = text.parse().map_err(|e| Fehler {
        zeile: fehlerzeile(text, &e),
    })?;
    let schluessel = feld.schluessel();
    match wert {
        Some(wert) => {
            let mut neu = wert.als_toml(feld);
            match dokument
                .get_mut(schluessel)
                .and_then(toml_edit::Item::as_value_mut)
            {
                Some(alt) => {
                    *neu.decor_mut() = alt.decor().clone();
                    *alt = neu;
                }
                None => ergaenzen(&mut dokument, schluessel, neu),
            }
        }
        None => entfernen(&mut dokument, schluessel),
    }
    Ok(dokument.to_string())
}

/// Kopie eines eingebauten Themes: eine vollständige, kommentierte Datei wie `tomate.toml`,
/// `bild` und `tray_zeichen` auskommentiert (SPEC 7.7).
pub fn kopie_eingebaut(theme: &Theme, name: &str) -> String {
    let wert = |feld: Feld, wert: Wert| wert.als_toml(feld).decorated("", "").to_string();
    let farbe = |feld: Feld, f: Farbe| wert(feld, Wert::Farbe(f));
    let f = &theme.farben;
    let kopf: String = name.chars().filter(|z| !z.is_control()).collect();
    format!(
        r##"# Theme „{kopf}“ – Rusty Pomodoro Overlay
# Ein eigenes Theme: Du kannst es hier oder im Einstellungsfenster (Aussehen) ändern.
# Fehlt ein Feld, gilt der Wert aus „Dunkel“.
# Farben als "#RRGGBB"; nur beim Hintergrund zählt "#RRGGBBAA" (AA = Deckkraft).

# Name im Menü Theme ▸
name = {name}

# Schrift für Zeit und Phasenwort: "ubuntu", "inter" oder "jetbrains_mono"
schrift = {schrift}

# Akzentfarben je Phase (Phasenwort, Balken, Ring, Aufblinken, Tray-Icon)
fokus = {fokus}
kurze_pause = {kurze_pause}
lange_pause = {lange_pause}

# Fläche des Overlays mit Deckkraft (gilt auch für das Bild)
hintergrund = {hintergrund}

# Zeit, volle Zyklus-Punkte, Symbole
vordergrund = {vordergrund}

# leere Zyklus-Punkte, Spur des Balkens
gedaempft = {gedaempft}

# Hintergrundbild (JPG oder PNG) neben dieser Datei
# bild = "bild.jpg"

# Ein Zeichen im Tray statt des Kreises, einfarbig in der Akzentfarbe
# tray_zeichen = "★"
"##,
        name = wert(Feld::Name, Wert::Text(name.to_owned())),
        schrift = wert(Feld::Schrift, Wert::Schrift(theme.schrift)),
        fokus = farbe(Feld::Fokus, f.fokus),
        kurze_pause = farbe(Feld::KurzePause, f.kurze_pause),
        lange_pause = farbe(Feld::LangePause, f.lange_pause),
        hintergrund = farbe(Feld::Hintergrund, f.hintergrund),
        vordergrund = farbe(Feld::Vordergrund, f.vordergrund),
        gedaempft = farbe(Feld::Gedaempft, f.gedaempft),
    )
}

/// Kopie eines eigenen Themes: der Dateitext unverändert, nur `name` neu (SPEC 7.7).
pub fn kopie_eigen(text: &str, name: &str) -> Result<String, Fehler> {
    feld_setzen(text, Feld::Name, Some(Wert::Text(name.to_owned())))
}

/// Ergänzt einen Schlüssel. Steht am Dateiende `# <schlüssel> = …` (wie in einer Kopie
/// eines eingebauten Themes), tritt er an diese Stelle; sonst kommt er ans Ende, unter
/// die Kommentare am Dateiende.
fn ergaenzen(dokument: &mut DocumentMut, schluessel: &str, wert: toml_edit::Value) {
    let anhang = dokument.trailing().as_str().unwrap_or("").to_owned();
    let mut start = 0;
    let (davor, danach) = loop {
        let Some(zeile) = anhang[start..].split_inclusive('\n').next() else {
            break (anhang.as_str(), "");
        };
        let ende = start + zeile.len();
        let auskommentiert = zeile
            .trim_start()
            .strip_prefix('#')
            .map(str::trim_start)
            .and_then(|z| z.strip_prefix(schluessel))
            .is_some_and(|z| z.trim_start().starts_with('='));
        if auskommentiert {
            break (&anhang[..start], &anhang[ende..]);
        }
        start = ende;
    };
    let (davor, danach) = (davor.to_owned(), danach.to_owned());
    dokument.set_trailing(danach);
    dokument.insert(schluessel, toml_edit::Item::Value(wert));
    if let Some(mut schluessel) = dokument.as_table_mut().key_mut(schluessel) {
        schluessel.leaf_decor_mut().set_prefix(davor);
    }
}

/// Entfernt einen Schlüssel; die Kommentare darüber wandern zum nächsten Schlüssel
/// bzw. ans Dateiende.
fn entfernen(dokument: &mut DocumentMut, schluessel: &str) {
    let tabelle = dokument.as_table();
    let Some(stelle) = tabelle.iter().position(|(s, _)| s == schluessel) else {
        return;
    };
    let kommentar = tabelle
        .key(schluessel)
        .and_then(|k| k.leaf_decor().prefix())
        .and_then(|p| p.as_str())
        .unwrap_or("")
        .to_owned();
    dokument.remove(schluessel);
    let naechster = dokument.as_table_mut().iter_mut().nth(stelle);
    match naechster {
        Some((mut naechster, _)) => {
            let alt = naechster
                .leaf_decor()
                .prefix()
                .and_then(|p| p.as_str())
                .unwrap_or("")
                .to_owned();
            naechster.leaf_decor_mut().set_prefix(kommentar + &alt);
        }
        None => {
            let alt = dokument.trailing().as_str().unwrap_or("").to_owned();
            dokument.set_trailing(kommentar + &alt);
        }
    }
}

/// Prozent (0–100) → Alphakanal: `round(p × 255 / 100)` (SPEC 7.7).
pub fn deckkraft_zu_alpha(prozent: u8) -> u8 {
    ((u32::from(prozent.min(100)) * 255 + 50) / 100) as u8
}

/// Alphakanal → Prozent: `round(a × 100 / 255)` (SPEC 7.7).
pub fn alpha_zu_deckkraft(alpha: u8) -> u8 {
    ((u32::from(alpha) * 100 + 127) / 255) as u8
}

/// Warum ein Name im Theme-Editor nicht gilt (SPEC 7.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Namensproblem {
    Fehlt,
    Vergeben,
}

/// Prüft einen Namen gegen die eingebauten und die eigenen Themes, ohne Beachtung der
/// Groß-/Kleinschreibung. `eigener`: beim Umbenennen der Schlüssel des Themes selbst
/// (es zählt nicht mit); `None` beim Kopieren, dann darf auch der aus dem Namen
/// abgeleitete Schlüssel nicht vergeben sein (Datei vorhanden, auch kaputt).
pub fn name_pruefen(
    name: &str,
    eigener: Option<&str>,
    themes: &[Themeeintrag],
) -> Option<Namensproblem> {
    let name = name.trim().to_lowercase();
    if name.is_empty() {
        return Some(Namensproblem::Fehlt);
    }
    let gleich = |s: &str| s.to_lowercase() == name;
    let eingebaut = eingebaute().iter().any(|(_, t)| gleich(&t.name));
    let eigen = themes.iter().any(|t| {
        !eigener.is_some_and(|e| e.eq_ignore_ascii_case(&t.schluessel)) && gleich(&t.name)
    });
    let schluessel_vergeben = eigener.is_none() && {
        let schluessel = schluessel_aus_name(&name);
        eingebaute().iter().any(|(s, _)| *s == schluessel)
            || themes
                .iter()
                .any(|t| t.schluessel.eq_ignore_ascii_case(&schluessel))
    };
    (eingebaut || eigen || schluessel_vergeben).then_some(Namensproblem::Vergeben)
}

/// 1-basierte Zeile, in der `toml_edit` den Fehler gefunden hat.
pub fn fehlerzeile(text: &str, fehler: &toml_edit::TomlError) -> usize {
    let stelle = fehler.span().map_or(0, |s| s.start).min(text.len());
    text.as_bytes()[..stelle]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

fn deckend(farbe: Option<Farbe>) -> Option<Farbe> {
    farbe.map(|f| Farbe { a: 255, ..f })
}

fn schrift_lesen(text: &str) -> Option<Schrift> {
    match text {
        "ubuntu" => Some(Schrift::Ubuntu),
        "inter" => Some(Schrift::Inter),
        "jetbrains_mono" => Some(Schrift::JetbrainsMono),
        _ => None,
    }
}

/// `#RRGGBB` oder `#RRGGBBAA`.
fn farbe_lesen(text: &str) -> Option<Farbe> {
    let hex = text.strip_prefix('#')?;
    if !(hex.len() == 6 || hex.len() == 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let teil = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    let a = if hex.len() == 8 { teil(6)? } else { 255 };
    Some(Farbe::rgba(teil(0)?, teil(2)?, teil(4)?, a))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn farbe(hex: u32) -> Farbe {
        Farbe::rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
    }

    fn datei() -> PathBuf {
        PathBuf::from(r"C:\Nutzer\.rusty_pomodoro_overlay\themes\pipboy.toml")
    }

    #[test]
    fn lesen_kennt_jedes_feld() {
        for feld in Feld::ALLE {
            let (_, warnungen) = lesen(&format!("{} = 1\n", feld.schluessel()), &datei()).unwrap();
            assert!(
                matches!(warnungen.as_slice(), [Warnung::Ungueltig { .. }]),
                "{feld:?}: {warnungen:?}"
            );
        }
    }

    #[test]
    fn jedes_feld_steht_auf_beiden_referenzseiten() {
        for seite in [
            "site/src/content/docs/themes/reference.md",
            "site/src/content/docs/de/themes/reference.md",
        ] {
            let pfad = Path::new(env!("CARGO_MANIFEST_DIR")).join(seite);
            let text = std::fs::read_to_string(&pfad)
                .unwrap_or_else(|e| panic!("{} nicht lesbar: {e}", pfad.display()));
            for feld in Feld::ALLE {
                let schluessel = format!("`{}`", feld.schluessel());
                assert!(text.contains(&schluessel), "{schluessel} fehlt in {seite}");
            }
        }
    }

    #[test]
    fn ein_bom_am_anfang_stoert_nicht() {
        let (theme, warnungen) = lesen("\u{FEFF}fokus = \"#33FF66\"\n", &datei()).unwrap();

        assert_eq!(warnungen, vec![]);
        assert_eq!(theme.farben.fokus, farbe(0x33FF66));
    }

    #[test]
    fn fehlende_felder_erben_von_dunkel() {
        let (theme, warnungen) = lesen("fokus = \"#33FF66\"\n", &datei()).unwrap();

        assert_eq!(warnungen, vec![]);
        assert_eq!(theme.name, "pipboy");
        assert_eq!(theme.farben.fokus, farbe(0x33FF66));
        assert_eq!(theme.farben.kurze_pause, farbe(0x4CAF50));
        assert_eq!(theme.farben.lange_pause, farbe(0x42A5F5));
        assert_eq!(
            theme.farben.hintergrund,
            Farbe {
                r: 0x1E,
                g: 0x1E,
                b: 0x1E,
                a: 0xD9
            }
        );
        assert_eq!(theme.farben.vordergrund, farbe(0xF0F0F0));
        assert_eq!(theme.farben.gedaempft, farbe(0x5A5A5A));
        assert_eq!(theme.schrift, Schrift::Ubuntu);
        assert_eq!(theme.bild, None);
        assert_eq!(theme.tray_zeichen, None);
    }

    #[test]
    fn das_beispiel_aus_der_spec_liest_alle_felder() {
        let text = r##"
name = "Pip-Boy"
schrift = "jetbrains_mono"
bild = "pipboy.jpg"
tray_zeichen = "☢"
fokus = "#33FF66"
kurze_pause = "#99FFAA"
lange_pause = "#66CCFF"
hintergrund = "#000000CC"
"##;
        let (theme, warnungen) = lesen(text, &datei()).unwrap();

        assert_eq!(warnungen, vec![]);
        assert_eq!(theme.name, "Pip-Boy");
        assert_eq!(theme.schrift, Schrift::JetbrainsMono);
        assert_eq!(
            theme.bild,
            Some(PathBuf::from(
                r"C:\Nutzer\.rusty_pomodoro_overlay\themes\pipboy.jpg"
            ))
        );
        assert_eq!(theme.tray_zeichen.as_deref(), Some("☢"));
        assert_eq!(theme.farben.kurze_pause, farbe(0x99FFAA));
        assert_eq!(
            theme.farben.hintergrund,
            Farbe {
                r: 0,
                g: 0,
                b: 0,
                a: 0xCC
            }
        );
    }

    #[test]
    fn nur_der_hintergrund_hat_eine_deckkraft() {
        let (theme, _) = lesen(
            "vordergrund = \"#11223344\"\ngedaempft = \"#AABBCC00\"\n",
            &datei(),
        )
        .unwrap();

        assert_eq!(theme.farben.vordergrund, farbe(0x112233));
        assert_eq!(theme.farben.gedaempft, farbe(0xAABBCC));
    }

    #[test]
    fn inter_ist_als_schrift_waehlbar() {
        let (theme, _) = lesen("schrift = \"inter\"\n", &datei()).unwrap();
        assert_eq!(theme.schrift, Schrift::Inter);
    }

    #[test]
    fn ungueltige_und_unbekannte_felder_werden_gemeldet_und_nehmen_dunkel() {
        let text = r##"
schrift = "comic_sans"
fokus = "rot"
kurze_pause = 5
lange_pause = "#12345"
hintergrund = "#GG0000"
bild = 3
tray_zeichen = true
farbe = "#FFFFFF"
"##;
        let (theme, warnungen) = lesen(text, &datei()).unwrap();

        let dunkel = dunkel();
        assert_eq!(theme.schrift, Schrift::Ubuntu);
        assert_eq!(theme.farben, dunkel.farben);
        assert_eq!(theme.bild, None);
        assert_eq!(theme.tray_zeichen, None);
        let warnungen: Vec<_> = warnungen
            .iter()
            .map(|w| match w {
                Warnung::Ungueltig { .. } => w.feld().to_owned(),
                Warnung::Unbekannt(feld) => format!("unbekannt {feld}"),
            })
            .collect();
        assert_eq!(
            warnungen,
            vec![
                "schrift".to_owned(),
                "fokus".to_owned(),
                "kurze_pause".to_owned(),
                "lange_pause".to_owned(),
                "hintergrund".to_owned(),
                "bild".to_owned(),
                "tray_zeichen".to_owned(),
                "unbekannt farbe".to_owned(),
            ]
        );
    }

    #[test]
    fn syntaxfehler_meldet_die_zeile() {
        let text = "name = \"Pip-Boy\"\n\nfokus = \"#33FF66\"\nkurze_pause = \n";

        assert_eq!(lesen(text, &datei()), Err(Fehler { zeile: 4 }));
    }

    #[test]
    fn eingebaut_sind_dunkel_und_hell_mit_den_farben_aus_der_spec() {
        let [(s1, dunkel), (s2, hell)] = eingebaute();

        assert_eq!((s1, dunkel.name.as_str()), ("dunkel", "Dunkel"));
        assert_eq!((s2, hell.name.as_str()), ("hell", "Hell"));
        assert_eq!(
            hell.farben,
            Farben {
                hintergrund: Farbe {
                    r: 0xF5,
                    g: 0xF5,
                    b: 0xF5,
                    a: 0xE6
                },
                vordergrund: farbe(0x202020),
                gedaempft: farbe(0xB0B0B0),
                fokus: farbe(0xC62828),
                kurze_pause: farbe(0x2E7D32),
                lange_pause: farbe(0x1565C0),
            }
        );
        assert_eq!(
            (hell.schrift, hell.bild, hell.tray_zeichen),
            (Schrift::Ubuntu, None, None)
        );
    }

    #[test]
    fn themeliste_sortiert_nach_name_und_markiert_reservierte_und_kaputte() {
        let theme = |name: &str| Theme {
            name: name.into(),
            ..dunkel()
        };
        let liste = themeliste(vec![
            ("pipboy".into(), Ok(theme("Pip-Boy"))),
            ("zebra".into(), Ok(theme("aqua"))),
            ("Hell".into(), Ok(theme("Mein Hell"))),
            ("kaputt".into(), Err(Fehler { zeile: 4 })),
        ]);

        let kurz: Vec<_> = liste
            .iter()
            .map(|e| (e.schluessel.as_str(), e.name.as_str(), e.zustand))
            .collect();
        assert_eq!(
            kurz,
            vec![
                ("zebra", "aqua", Themezustand::Gueltig),
                ("kaputt", "kaputt", Themezustand::Syntaxfehler { zeile: 4 }),
                ("Hell", "Mein Hell", Themezustand::Reserviert),
                ("pipboy", "Pip-Boy", Themezustand::Gueltig),
            ]
        );
    }

    #[test]
    fn schluessel_aus_name_folgt_der_regel_aus_7_7() {
        assert_eq!(schluessel_aus_name("Meine Tomate!"), "meine-tomate");
        assert_eq!(
            schluessel_aus_name("Grüße aus Köln, Bärbel"),
            "gruesse-aus-koeln-baerbel"
        );
        assert_eq!(schluessel_aus_name("ÄÖÜ"), "aeoeue");
        assert_eq!(schluessel_aus_name("--a  ++  b--"), "a-b");
        assert_eq!(schluessel_aus_name("Dunkel Kopie 2"), "dunkel-kopie-2");
        assert_eq!(schluessel_aus_name("☢ é!"), "theme");
        assert_eq!(schluessel_aus_name(""), "theme");
    }

    fn eintraege() -> Vec<Themeeintrag> {
        let eintrag = |schluessel: &str, name: &str, zustand| Themeeintrag {
            schluessel: schluessel.into(),
            name: name.into(),
            zustand,
            bild_fehlt: false,
        };
        vec![
            eintrag("tomate", "Tomate", Themezustand::Gueltig),
            eintrag("kaputt", "kaputt", Themezustand::Syntaxfehler { zeile: 2 }),
            eintrag("alter-name", "Neuer Name", Themezustand::Gueltig),
        ]
    }

    #[test]
    fn umbenennen_prueft_namen_ohne_gross_und_kleinschreibung_ausser_dem_eigenen() {
        let themes = eintraege();
        let pruefen = |name| name_pruefen(name, Some("tomate"), &themes);

        assert_eq!(pruefen("Tomate"), None, "der eigene Name");
        assert_eq!(pruefen("TOMATE rot"), None);
        assert_eq!(pruefen(""), Some(Namensproblem::Fehlt));
        assert_eq!(pruefen("   "), Some(Namensproblem::Fehlt));
        assert_eq!(pruefen("dunkel"), Some(Namensproblem::Vergeben));
        assert_eq!(pruefen("HELL"), Some(Namensproblem::Vergeben));
        assert_eq!(pruefen("neuer name"), Some(Namensproblem::Vergeben));
        assert_eq!(pruefen("Kaputt"), Some(Namensproblem::Vergeben));
        assert_eq!(
            pruefen("alter name"),
            None,
            "Schlüssel zählt beim Umbenennen nicht"
        );
    }

    #[test]
    fn kopieren_prueft_auch_den_abgeleiteten_schluessel() {
        let themes = eintraege();
        let pruefen = |name| name_pruefen(name, None, &themes);

        assert_eq!(pruefen("Tomate Kopie"), None);
        assert_eq!(pruefen(""), Some(Namensproblem::Fehlt));
        assert_eq!(pruefen("tomate"), Some(Namensproblem::Vergeben));
        assert_eq!(
            pruefen("Dunkel!"),
            Some(Namensproblem::Vergeben),
            "Schlüssel dunkel"
        );
        assert_eq!(
            pruefen("Alter Name"),
            Some(Namensproblem::Vergeben),
            "Datei vorhanden"
        );
        assert_eq!(
            pruefen("KAPUTT!!"),
            Some(Namensproblem::Vergeben),
            "auch kaputt"
        );
    }

    #[test]
    fn deckkraft_und_alpha_rechnen_wie_in_7_7() {
        assert_eq!(deckkraft_zu_alpha(0), 0);
        assert_eq!(deckkraft_zu_alpha(85), 0xD9);
        assert_eq!(deckkraft_zu_alpha(100), 255);
        assert_eq!(alpha_zu_deckkraft(0), 0);
        assert_eq!(alpha_zu_deckkraft(0xD9), 85);
        assert_eq!(alpha_zu_deckkraft(0xE6), 90);
        assert_eq!(alpha_zu_deckkraft(255), 100);
    }

    const PROBE: &str = r##"# Kopf
name = "Probe"

# Akzent
fokus = "#f2553a"        # tomatenrot
hintergrund = "#13221AD9"
vordergrund = "#EAF5E4"
"##;

    #[test]
    fn feld_setzen_ersetzt_den_wert_und_behaelt_kommentare() {
        let text = feld_setzen(
            PROBE,
            Feld::Fokus,
            Some(Wert::Farbe(Farbe::rgb(0xAB, 0x0C, 0xEF))),
        );
        let text = feld_setzen(
            &text.unwrap(),
            Feld::Hintergrund,
            Some(Wert::Farbe(Farbe::rgba(1, 2, 3, 0xFF))),
        );
        let text = feld_setzen(
            &text.unwrap(),
            Feld::Vordergrund,
            Some(Wert::Farbe(Farbe::rgba(0, 0, 0, 0x10))),
        );
        let text = feld_setzen(
            &text.unwrap(),
            Feld::Name,
            Some(Wert::Text("Sag \"Hallo\"".into())),
        );

        assert_eq!(
            text.unwrap(),
            r##"# Kopf
name = 'Sag "Hallo"'

# Akzent
fokus = "#AB0CEF"        # tomatenrot
hintergrund = "#010203FF"
vordergrund = "#000000"
"##
        );
    }

    const MIT_VORLAGE: &str = r##"name = "Probe"

# Hintergrundbild
# bild = "bild.jpg"

# Tray
# tray_zeichen = "★"
"##;

    #[test]
    fn feld_setzen_ergaenzt_an_der_auskommentierten_zeile_sonst_am_ende() {
        let text = feld_setzen(MIT_VORLAGE, Feld::Bild, Some(Wert::Text("foto.jpg".into())));
        let text = feld_setzen(
            &text.unwrap(),
            Feld::Schrift,
            Some(Wert::Schrift(Schrift::JetbrainsMono)),
        );

        assert_eq!(
            text.unwrap(),
            r##"name = "Probe"

# Hintergrundbild
bild = "foto.jpg"

# Tray
# tray_zeichen = "★"
schrift = "jetbrains_mono"
"##
        );
    }

    #[test]
    fn feld_setzen_mit_none_loescht_das_feld_und_behaelt_den_kommentar_darueber() {
        let text = r##"name = "Probe"

# Hintergrundbild
bild = "foto.jpg"

# Tray
tray_zeichen = "★"
"##;
        let text = feld_setzen(text, Feld::Bild, None).unwrap();
        assert_eq!(
            text,
            r##"name = "Probe"

# Hintergrundbild

# Tray
tray_zeichen = "★"
"##
        );
        let text = feld_setzen(&text, Feld::TrayZeichen, None).unwrap();
        assert_eq!(
            text,
            r##"name = "Probe"

# Hintergrundbild

# Tray
"##
        );
        assert_eq!(
            feld_setzen(&text, Feld::Bild, None).unwrap(),
            text,
            "fehlt schon"
        );
    }

    #[test]
    fn feld_setzen_verweigert_eine_kaputte_datei() {
        assert_eq!(
            feld_setzen(
                "name = \"a\"
fokus = 
",
                Feld::Fokus,
                None
            ),
            Err(Fehler { zeile: 2 })
        );
    }

    #[test]
    fn das_beispiel_theme_liest_sich_ohne_warnung_mit_allen_feldern() {
        let ordner = PathBuf::from(r"C:\Nutzer\.rusty_pomodoro_overlay\themes");
        let (theme, warnungen) = lesen(
            include_str!("../assets/tomate.toml"),
            &ordner.join("tomate.toml"),
        )
        .unwrap();

        assert_eq!(warnungen, []);
        assert_eq!(
            theme,
            Theme {
                name: "Tomate".into(),
                schrift: Schrift::JetbrainsMono,
                farben: Farben {
                    fokus: Farbe::rgb(0xF2, 0x55, 0x3A),
                    kurze_pause: Farbe::rgb(0x8B, 0xD4, 0x5B),
                    lange_pause: Farbe::rgb(0xE8, 0xC5, 0x47),
                    hintergrund: Farbe::rgba(0x13, 0x22, 0x1A, 0xD9),
                    vordergrund: Farbe::rgb(0xEA, 0xF5, 0xE4),
                    gedaempft: Farbe::rgb(0x3F, 0x5A, 0x47),
                },
                bild: Some(ordner.join("tomate.png")),
                tray_zeichen: Some("🍅".into()),
            }
        );
    }

    #[test]
    fn kopie_eigen_ersetzt_nur_den_namen_und_behaelt_alles_andere() {
        let quelle = include_str!("../assets/tomate.toml");
        let kopie = kopie_eigen(quelle, "Tomate Kopie").unwrap();

        assert_eq!(
            kopie,
            quelle.replace("name = \"Tomate\"", "name = \"Tomate Kopie\"")
        );
    }

    #[test]
    fn kopie_eigen_ergaenzt_einen_fehlenden_namen() {
        let kopie = kopie_eigen(
            "# nur Fokus
fokus = \"#33FF66\"
",
            "Grün",
        )
        .unwrap();

        assert_eq!(
            kopie,
            "# nur Fokus
fokus = \"#33FF66\"
name = \"Grün\"
"
        );
    }

    #[test]
    fn kopie_eingebaut_liest_sich_ohne_warnung_zum_selben_theme() {
        for (_, eingebaut) in eingebaute() {
            let name = format!("{} Kopie", eingebaut.name);
            let text = kopie_eingebaut(&eingebaut, &name);

            let (gelesen, warnungen) = lesen(&text, &datei()).unwrap();
            assert_eq!(warnungen, vec![]);
            assert_eq!(
                gelesen,
                Theme {
                    name: name.clone(),
                    ..eingebaut
                }
            );
            assert!(text.starts_with(&format!(
                "# Theme „{name}“ – Rusty Pomodoro Overlay
"
            )));
            let zeilen: Vec<_> = text.lines().collect();
            assert!(zeilen.contains(&"# bild = \"bild.jpg\""), "{text}");
            assert!(zeilen.contains(&"# tray_zeichen = \"★\""), "{text}");
        }
    }

    #[test]
    fn ungueltige_werte_nennen_feld_wert_und_grund() {
        let text = r##"
fokus = "#GGG"
kurze_pause = 5
schrift = "comic_sans"
bild = 3
farbe = "#FFFFFF"
"##;
        let (_, warnungen) = lesen(text, &datei()).unwrap();

        let texte: Vec<_> = warnungen.iter().map(Warnung::text).collect();
        assert_eq!(
            texte,
            vec![
                "fokus: \"#GGG\" ist keine Farbe",
                "kurze_pause: 5 ist keine Farbe",
                "schrift: \"comic_sans\" ist keine Schrift",
                "bild: 3 ist kein Text",
                "unbekanntes Feld farbe",
            ]
        );
        assert_eq!(warnungen[0].feld(), "fokus");
    }
}
