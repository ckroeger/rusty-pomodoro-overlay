//! Der Theme-Ordner (SPEC 7.3, 7.4, 7.7): im Sekundentakt gelesen, ohne Datei-Watcher.
//! Neu geparst wird nur, was sich laut Änderungszeitpunkt geändert hat. Ab v1.1.0
//! schreibt er Änderungen aus dem Theme-Editor nach 1 s Ruhe, kopiert Themes und übernimmt Bilder.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

use crate::theme::{self, Feld, Theme, Themeeintrag, Warnung, Wert};

/// Ruhezeit, nach der Änderungen am Theme geschrieben werden.
const VERZOEGERUNG: Duration = Duration::from_secs(1);

/// Beispiel-Theme *Tomate* (SPEC 2.3, 7.3)
static TOMATE_TOML: &str = include_str!("../assets/tomate.toml");
static TOMATE_PNG: &[u8] = include_bytes!("../assets/tomate.png");

#[derive(Debug)]
struct Datei {
    geaendert: Option<SystemTime>,
    /// Dateitext samt noch nicht geschriebener Änderungen
    text: String,
    ergebnis: Result<Theme, theme::Fehler>,
    warnungen: Vec<Warnung>,
    bild_fehlt: bool,
}

impl Datei {
    /// `text` ist `None`, wenn die Datei nicht lesbar ist (z. B. kein UTF-8); das gilt
    /// wie ein Syntaxfehler in Zeile 1.
    fn neu(pfad: &Path, text: Option<String>, geaendert: Option<SystemTime>) -> Self {
        let mut datei = Self {
            geaendert,
            text: String::new(),
            ergebnis: Err(theme::Fehler { zeile: 1 }),
            warnungen: Vec::new(),
            bild_fehlt: false,
        };
        if let Some(text) = text {
            datei.text_setzen(pfad, text);
        }
        datei
    }

    fn text_setzen(&mut self, pfad: &Path, text: String) {
        match theme::lesen(&text, pfad) {
            Ok((t, w)) => {
                self.ergebnis = Ok(t);
                self.warnungen = w;
            }
            Err(f) => {
                self.ergebnis = Err(f);
                self.warnungen = Vec::new();
            }
        }
        self.text = text;
    }
}

/// Was Schreiben und Sichern brauchen; geteilt mit [`Themesicherung`] für `WM_ENDSESSION`.
#[derive(Debug, Default)]
struct Schreiber {
    ordner: PathBuf,
    /// noch nicht geschriebene Felder je Schlüssel, in Reihenfolge der Änderung
    ausstehend: BTreeMap<String, Vec<(Feld, Option<Wert>)>>,
    faellig: Option<Instant>,
    /// Änderungszeitpunkte nach eigenem Schreiben, die `takt` noch nicht gesehen hat
    eigene: BTreeMap<String, Option<SystemTime>>,
    schreibfehler: bool,
}

impl Schreiber {
    /// Liest jede betroffene Datei frisch, setzt nur die ausstehenden Felder und schreibt
    /// atomar. Eine kaputte Datei bleibt unberührt, ihre Werte bleiben ausstehend.
    fn schreiben(&mut self) {
        for (schluessel, felder) in std::mem::take(&mut self.ausstehend) {
            let pfad = self.ordner.join(format!("{schluessel}.toml"));
            let neu = fs::read_to_string(&pfad).ok().and_then(|text| {
                felder.iter().try_fold(text, |text, (feld, wert)| {
                    theme::feld_setzen(&text, *feld, wert.clone()).ok()
                })
            });
            match neu {
                Some(neu) if atomar_schreiben(&pfad, &neu).is_ok() => {
                    let zeit = fs::metadata(&pfad).and_then(|m| m.modified()).ok();
                    self.eigene.insert(schluessel, zeit);
                }
                // Syntaxfehler: nicht schreiben; `takt` erkennt die kaputte Datei
                None => {
                    self.ausstehend.insert(schluessel, felder);
                }
                Some(_) => {
                    self.schreibfehler = true;
                    self.ausstehend.insert(schluessel, felder);
                }
            }
        }
        if self.ausstehend.is_empty() {
            self.faellig = None;
            self.schreibfehler = false;
        }
    }
}

fn atomar_schreiben(pfad: &Path, text: &str) -> std::io::Result<()> {
    let tmp = pfad.with_extension("toml.tmp");
    let ergebnis = fs::write(&tmp, text).and_then(|()| fs::rename(&tmp, pfad));
    if ergebnis.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    ergebnis
}

/// Klonbarer Griff, um ausstehende Theme-Änderungen aus der Fensterprozedur zu schreiben
/// (`WM_ENDSESSION`, SPEC 10.4).
#[derive(Debug, Clone)]
pub struct Themesicherung(Arc<Mutex<Schreiber>>);

impl Themesicherung {
    /// Schreibt alles Ausstehende. Hält gerade jemand die Sperre, passiert nichts.
    pub fn sichern(&self) {
        if let Ok(mut schreiber) = self.0.try_lock() {
            schreiber.schreiben();
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kopierfehler {
    /// Name leer, Name oder Schlüssel schon vergeben
    Vergeben,
    /// Quelle nicht lesbar oder Datei nicht geschrieben
    Fehlgeschlagen,
}

pub struct Themeordner {
    pfad: PathBuf,
    /// nach Dateiname ohne Endung
    dateien: BTreeMap<String, Datei>,
    schreiber: Arc<Mutex<Schreiber>>,
}

impl Themeordner {
    /// Liest noch nichts; das macht der erste [`Themeordner::takt`].
    pub fn neu(pfad: &Path) -> Self {
        Self {
            pfad: pfad.to_owned(),
            dateien: BTreeMap::new(),
            schreiber: Arc::new(Mutex::new(Schreiber {
                ordner: pfad.to_owned(),
                ..Schreiber::default()
            })),
        }
    }

    pub fn pfad(&self) -> &Path {
        &self.pfad
    }

    /// Fehlt der Ordner, legt ihn an und schreibt das Beispiel-Theme *Tomate* hinein
    /// (SPEC 7.3), erst das Bild, dann die Datei. Fehler werden still übergangen.
    pub fn beispiel_anlegen(&self) {
        let eltern = self.pfad.parent().unwrap_or(Path::new(""));
        let _ = fs::create_dir_all(eltern)
            .and_then(|()| fs::create_dir(&self.pfad))
            .and_then(|()| fs::write(self.pfad.join("tomate.png"), TOMATE_PNG))
            .and_then(|()| atomar_schreiben(&self.pfad.join("tomate.toml"), TOMATE_TOML));
    }

    /// Griff für `WM_ENDSESSION` (SPEC 10.4).
    pub fn sicherung(&self) -> Themesicherung {
        Themesicherung(Arc::clone(&self.schreiber))
    }

    /// Schreibt alles Ausstehende sofort: beim Schließen des Fensters, vor einem
    /// Theme-Wechsel und beim *Beenden* (SPEC 7.7).
    pub fn sichern(&self) {
        self.schreiber().schreiben();
    }

    /// Ein Schreibvorgang ist fehlgeschlagen; gilt bis zum nächsten erfolgreichen.
    pub fn schreibfehler(&self) -> bool {
        self.schreiber().schreibfehler
    }

    fn schreiber(&self) -> MutexGuard<'_, Schreiber> {
        self.schreiber.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn dateipfad(&self, schluessel: &str) -> PathBuf {
        self.pfad.join(format!("{schluessel}.toml"))
    }

    /// Ändert ein Feld eines eigenen Themes: sofort im Speicher, in der Datei nach 1 s Ruhe.
    /// Bei einer kaputten oder unbekannten Datei passiert nichts.
    pub fn aendern(&mut self, schluessel: &str, feld: Feld, wert: Option<Wert>, jetzt: Instant) {
        let pfad = self.dateipfad(schluessel);
        let Some(datei) = self.dateien.get_mut(schluessel) else {
            return;
        };
        if datei.ergebnis.is_err() {
            return;
        }
        let Ok(text) = theme::feld_setzen(&datei.text, feld, wert.clone()) else {
            return;
        };
        datei.text_setzen(&pfad, text);
        let mut schreiber = self.schreiber();
        let felder = schreiber
            .ausstehend
            .entry(schluessel.to_owned())
            .or_default();
        felder.retain(|(f, _)| *f != feld);
        felder.push((feld, wert));
        schreiber.faellig = Some(jetzt + VERZOEGERUNG);
    }

    /// Schreibt Fälliges, liest dann Dateinamen und Änderungszeitpunkte und parst nur Neues
    /// und von Hand Geändertes. Liefert, ob sich etwas geändert hat.
    pub fn takt(&mut self, jetzt: Instant) -> bool {
        let schreiber = Arc::clone(&self.schreiber);
        let mut schreiber = schreiber.lock().unwrap_or_else(|e| e.into_inner());
        if schreiber.faellig.is_some_and(|f| jetzt >= f) {
            schreiber.schreiben();
        }
        let mut gefunden = BTreeMap::new();
        if let Ok(eintraege) = fs::read_dir(&self.pfad) {
            for eintrag in eintraege.flatten() {
                let pfad = eintrag.path();
                if pfad
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("toml"))
                    && let Some(stamm) = pfad.file_stem()
                {
                    let geaendert = eintrag.metadata().and_then(|m| m.modified()).ok();
                    gefunden.insert(stamm.to_string_lossy().into_owned(), (pfad, geaendert));
                }
            }
        }
        let mut veraendert = false;
        let vorher = self.dateien.len();
        self.dateien
            .retain(|schluessel, _| gefunden.contains_key(schluessel));
        veraendert |= self.dateien.len() != vorher;
        for (schluessel, (pfad, geaendert)) in gefunden {
            let eigen = schreiber.eigene.remove(&schluessel);
            match self.dateien.get_mut(&schluessel) {
                Some(d) if d.geaendert == geaendert => {}
                Some(d) if eigen == Some(geaendert) => d.geaendert = geaendert,
                _ => {
                    // neu oder von Hand geändert: der Stand aus der Datei gewinnt
                    schreiber.ausstehend.remove(&schluessel);
                    let text = fs::read_to_string(&pfad).ok();
                    self.dateien
                        .insert(schluessel.clone(), Datei::neu(&pfad, text, geaendert));
                    veraendert = true;
                }
            }
            let datei = self
                .dateien
                .get_mut(&schluessel)
                .expect("eben eingefügt oder bekannt");
            let bild_fehlt = datei
                .ergebnis
                .as_ref()
                .is_ok_and(|t| t.bild.as_ref().is_some_and(|b| !b.is_file()));
            veraendert |= datei.bild_fehlt != bild_fehlt;
            datei.bild_fehlt = bild_fehlt;
        }
        if schreiber.ausstehend.is_empty() {
            schreiber.faellig = None;
        }
        veraendert
    }

    /// Die eigenen Themes fürs Menü.
    pub fn liste(&self) -> Vec<Themeeintrag> {
        let mut liste = theme::themeliste(
            self.dateien
                .iter()
                .map(|(schluessel, d)| (schluessel.clone(), d.ergebnis.clone()))
                .collect(),
        );
        for eintrag in &mut liste {
            eintrag.bild_fehlt = self.dateien[&eintrag.schluessel].bild_fehlt;
        }
        liste
    }

    /// Kopiert ein eingebautes oder eigenes Theme unter neuem Namen (SPEC 7.7): legt bei
    /// Bedarf den Ordner an und schreibt `<schlüssel>.toml` atomar. Liefert den Schlüssel.
    pub fn kopieren(&mut self, quelle: &str, name: &str) -> Result<String, Kopierfehler> {
        let schluessel = theme::schluessel_aus_name(name);
        let pfad = self.dateipfad(&schluessel);
        if theme::name_pruefen(name, None, &self.liste()).is_some() || pfad.exists() {
            return Err(Kopierfehler::Vergeben);
        }
        let name = name.trim();
        let text = match theme::eingebaute().into_iter().find(|(s, _)| *s == quelle) {
            Some((_, eingebaut)) => theme::kopie_eingebaut(&eingebaut, name),
            None => {
                let datei = self
                    .dateien
                    .get(quelle)
                    .ok_or(Kopierfehler::Fehlgeschlagen)?;
                theme::kopie_eigen(&datei.text, name).map_err(|_| Kopierfehler::Fehlgeschlagen)?
            }
        };
        fs::create_dir_all(&self.pfad)
            .and_then(|()| atomar_schreiben(&pfad, &text))
            .map_err(|_| Kopierfehler::Fehlgeschlagen)?;
        let geaendert = fs::metadata(&pfad).and_then(|m| m.modified()).ok();
        self.dateien
            .insert(schluessel.clone(), Datei::neu(&pfad, Some(text), geaendert));
        Ok(schluessel)
    }

    /// Übernimmt ein gewähltes Bild in den Theme-Ordner (SPEC 7.7) und liefert den Dateinamen
    /// für `bild`. Liegt es schon dort, wird nichts kopiert. Eine gleichnamige Datei mit
    /// gleichem Inhalt wird genommen, bei anderem Inhalt wird hochgezählt (`foto-2.jpg`).
    pub fn bild_uebernehmen(&self, quelle: &Path) -> std::io::Result<String> {
        let name = quelle
            .file_name()
            .ok_or(std::io::ErrorKind::InvalidInput)?
            .to_string_lossy()
            .into_owned();
        let im_ordner = |p: &Path| -> Option<bool> {
            let ordner = fs::canonicalize(&self.pfad).ok()?;
            Some(fs::canonicalize(p.parent()?).ok()? == ordner)
        };
        if im_ordner(quelle) == Some(true) {
            return Ok(name);
        }
        fs::create_dir_all(&self.pfad)?;
        let inhalt = fs::read(quelle)?;
        let stamm = Path::new(&name)
            .file_stem()
            .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
        let endung = Path::new(&name)
            .extension()
            .map_or_else(String::new, |e| format!(".{}", e.to_string_lossy()));
        for n in 1.. {
            let kandidat = if n == 1 {
                name.clone()
            } else {
                format!("{stamm}-{n}{endung}")
            };
            let ziel = self.pfad.join(&kandidat);
            match fs::read(&ziel) {
                Ok(vorhanden) if vorhanden == inhalt => return Ok(kandidat),
                Ok(_) => continue,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    fs::write(&ziel, &inhalt)?;
                    return Ok(kandidat);
                }
                Err(e) => return Err(e),
            }
        }
        unreachable!("1.. endet nicht")
    }

    /// Ungültige und unbekannte Felder eines eigenen Themes, fürs ⚠ im Theme-Editor.
    pub fn warnungen(&self, schluessel: &str) -> &[Warnung] {
        self.dateien
            .get(schluessel)
            .map_or(&[], |d| d.warnungen.as_slice())
    }

    /// Ein wählbares eigenes Theme (nicht kaputt, nicht reserviert).
    pub fn theme(&self, schluessel: &str) -> Option<&Theme> {
        let reserviert = theme::eingebaute()
            .iter()
            .any(|(s, _)| s.eq_ignore_ascii_case(schluessel));
        if reserviert {
            return None;
        }
        self.dateien.get(schluessel)?.ergebnis.as_ref().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::Duration;

    use crate::theme::{Farbe, Feld, Wert};

    const PROBE: &str = "# Probe
name = \"Probe\"
fokus = \"#111111\" # rot
";

    fn rot() -> Option<Wert> {
        Some(Wert::Farbe(Farbe::rgb(0xAB, 0xCD, 0xEF)))
    }

    fn testordner(name: &str) -> PathBuf {
        let ordner = std::env::temp_dir().join(format!(
            "rusty-pomodoro-test-{}-themes-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&ordner);
        fs::create_dir_all(&ordner).unwrap();
        ordner
    }

    fn namen(ordner: &Themeordner) -> Vec<(String, String, theme::Themezustand, bool)> {
        ordner
            .liste()
            .into_iter()
            .map(|e| (e.schluessel, e.name, e.zustand, e.bild_fehlt))
            .collect()
    }

    #[test]
    fn liest_nur_toml_dateien_sortiert_und_markiert_kaputte() {
        let pfad = testordner("lesen");
        fs::write(
            pfad.join("pipboy.toml"),
            "name = \"Pip-Boy\"\nfokus = \"#33FF66\"\n",
        )
        .unwrap();
        fs::write(pfad.join("aqua.toml"), "fokus = \n").unwrap();
        fs::write(pfad.join("notiz.txt"), "kein Theme").unwrap();
        let mut ordner = Themeordner::neu(&pfad);

        assert!(ordner.takt(Instant::now()));

        use theme::Themezustand::*;
        assert_eq!(
            namen(&ordner),
            vec![
                (
                    "aqua".into(),
                    "aqua".into(),
                    Syntaxfehler { zeile: 1 },
                    false
                ),
                ("pipboy".into(), "Pip-Boy".into(), Gueltig, false),
            ]
        );
        assert_eq!(ordner.theme("pipboy").map(|t| t.farben.fokus.g), Some(0xFF));
        assert_eq!(ordner.theme("aqua"), None);
    }

    #[test]
    fn fehlender_ordner_ergibt_eine_leere_liste_und_wird_nicht_angelegt() {
        let pfad = testordner("fehlt").join("gibt-es-nicht");
        let mut ordner = Themeordner::neu(&pfad);

        assert!(!ordner.takt(Instant::now()));

        assert_eq!(ordner.liste(), vec![]);
        assert!(!pfad.exists());
    }

    /// Schreibt mit sicher anderem Änderungszeitpunkt.
    fn schreiben(pfad: &Path, text: &str, sekunden_spaeter: u64) {
        fs::write(pfad, text).unwrap();
        let zeit = SystemTime::now() + std::time::Duration::from_secs(sekunden_spaeter);
        fs::File::options()
            .write(true)
            .open(pfad)
            .unwrap()
            .set_modified(zeit)
            .unwrap();
    }

    #[test]
    fn erkennt_geaenderte_neue_und_geloeschte_dateien() {
        let pfad = testordner("aenderungen");
        schreiben(&pfad.join("a.toml"), "name = \"Alt\"\n", 0);
        schreiben(&pfad.join("b.toml"), "", 0);
        let mut ordner = Themeordner::neu(&pfad);
        ordner.takt(Instant::now());
        assert!(!ordner.takt(Instant::now()), "nichts geändert");

        schreiben(&pfad.join("a.toml"), "name = \"Neu\"\n", 2);
        fs::remove_file(pfad.join("b.toml")).unwrap();
        schreiben(&pfad.join("c.toml"), "", 0);

        assert!(ordner.takt(Instant::now()));
        let liste: Vec<_> = ordner
            .liste()
            .into_iter()
            .map(|e| (e.schluessel, e.name))
            .collect();
        assert_eq!(
            liste,
            vec![("c".into(), "c".into()), ("a".into(), "Neu".into())]
        );
    }

    #[test]
    fn fehlendes_bild_wird_markiert_und_wiederkommen_erkannt() {
        let pfad = testordner("bild");
        fs::write(pfad.join("foto.toml"), "bild = \"foto.jpg\"\n").unwrap();
        let mut ordner = Themeordner::neu(&pfad);
        ordner.takt(Instant::now());
        assert!(ordner.liste()[0].bild_fehlt);

        fs::write(pfad.join("foto.jpg"), b"irgendwas").unwrap();

        assert!(ordner.takt(Instant::now()));
        assert!(!ordner.liste()[0].bild_fehlt);
        assert!(ordner.theme("foto").is_some(), "bleibt wählbar");
    }

    #[test]
    fn reservierte_namen_sind_nicht_waehlbar() {
        let pfad = testordner("reserviert");
        fs::write(pfad.join("Hell.toml"), "").unwrap();
        let mut ordner = Themeordner::neu(&pfad);
        ordner.takt(Instant::now());

        assert_eq!(ordner.liste()[0].zustand, theme::Themezustand::Reserviert);
        assert_eq!(ordner.theme("Hell"), None);
    }

    #[test]
    fn aendern_gilt_sofort_und_wird_nach_einer_sekunde_ruhe_geschrieben() {
        let pfad = testordner("aendern");
        let datei = pfad.join("probe.toml");
        fs::write(&datei, PROBE).unwrap();
        let t0 = Instant::now();
        let mut ordner = Themeordner::neu(&pfad);
        ordner.takt(t0);

        ordner.aendern(
            "probe",
            Feld::Fokus,
            Some(Wert::Farbe(Farbe::rgb(1, 2, 3))),
            t0,
        );
        ordner.aendern("probe", Feld::Fokus, rot(), t0 + Duration::from_millis(500));

        assert_eq!(
            ordner.theme("probe").unwrap().farben.fokus,
            Farbe::rgb(0xAB, 0xCD, 0xEF)
        );
        ordner.takt(t0 + Duration::from_millis(1499));
        assert_eq!(
            fs::read_to_string(&datei).unwrap(),
            PROBE,
            "noch keine Sekunde Ruhe"
        );

        ordner.takt(t0 + Duration::from_millis(1500));
        assert_eq!(
            fs::read_to_string(&datei).unwrap(),
            "# Probe
name = \"Probe\"
fokus = \"#ABCDEF\" # rot
"
        );
        assert!(!pfad.join("probe.toml.tmp").exists());
    }

    #[test]
    fn beispiel_anlegen_schreibt_tomate_in_einen_fehlenden_ordner() {
        let pfad = testordner("beispiel-fehlt").join("themes");
        let ordner = Themeordner::neu(&pfad);

        ordner.beispiel_anlegen();

        assert_eq!(
            fs::read(pfad.join("tomate.png")).unwrap(),
            include_bytes!("../assets/tomate.png")
        );
        assert_eq!(
            fs::read_to_string(pfad.join("tomate.toml")).unwrap(),
            include_str!("../assets/tomate.toml")
        );
        assert!(!pfad.join("tomate.toml.tmp").exists());
    }

    #[test]
    fn beispiel_anlegen_laesst_einen_vorhandenen_leeren_ordner_leer() {
        let pfad = testordner("beispiel-da");
        let ordner = Themeordner::neu(&pfad);

        ordner.beispiel_anlegen();

        assert_eq!(fs::read_dir(&pfad).unwrap().count(), 0);
    }

    /// Ordner mit `probe.toml` (Inhalt `PROBE`), schon einmal eingelesen.
    fn mit_probe(name: &str) -> (PathBuf, Themeordner, Instant) {
        let pfad = testordner(name);
        fs::write(pfad.join("probe.toml"), PROBE).unwrap();
        let t0 = Instant::now();
        let mut ordner = Themeordner::neu(&pfad);
        ordner.takt(t0);
        (pfad.join("probe.toml"), ordner, t0)
    }

    #[test]
    fn die_sicherung_schreibt_sofort() {
        let (datei, mut ordner, t0) = mit_probe("sichern");
        let griff = ordner.sicherung();

        ordner.aendern("probe", Feld::Fokus, rot(), t0);
        griff.sichern();

        assert!(
            fs::read_to_string(&datei)
                .unwrap()
                .contains("fokus = \"#ABCDEF\" # rot")
        );
    }

    #[test]
    fn in_eine_kaputte_datei_wird_nie_geschrieben() {
        let (datei, mut ordner, t0) = mit_probe("kaputt");
        ordner.aendern("probe", Feld::Fokus, rot(), t0);
        schreiben(&datei, "name = \n", 2);

        ordner.sichern();
        ordner.takt(t0 + Duration::from_secs(2));

        assert_eq!(fs::read_to_string(&datei).unwrap(), "name = \n");
        assert_eq!(ordner.theme("probe"), None, "Rückfall auf Dunkel");
        assert!(!ordner.schreibfehler(), "kein Schreibfehler, nur gesperrt");
    }

    #[test]
    fn eigenes_schreiben_loest_kein_neueinlesen_aus() {
        let (_, mut ordner, t0) = mit_probe("eigen");
        ordner.aendern("probe", Feld::Fokus, rot(), t0);

        assert!(
            !ordner.takt(t0 + Duration::from_secs(1)),
            "geschrieben, nicht neu gelesen"
        );
        assert!(!ordner.takt(t0 + Duration::from_secs(2)));
        assert_eq!(
            ordner.theme("probe").unwrap().farben.fokus,
            Farbe::rgb(0xAB, 0xCD, 0xEF)
        );
    }

    #[test]
    fn eine_hand_aenderung_verwirft_noch_nicht_geschriebenes() {
        let (datei, mut ordner, t0) = mit_probe("hand");
        ordner.aendern("probe", Feld::Fokus, rot(), t0);
        schreiben(&datei, "name = \"Von Hand\"\n", 2);

        assert!(ordner.takt(t0 + Duration::from_millis(500)));
        ordner.takt(t0 + Duration::from_secs(2));
        ordner.sichern();

        assert_eq!(fs::read_to_string(&datei).unwrap(), "name = \"Von Hand\"\n");
        let theme = ordner.theme("probe").unwrap();
        assert_eq!(theme.name, "Von Hand");
        assert_eq!(theme.farben.fokus, crate::theme::dunkel().farben.fokus);
    }

    #[test]
    fn ein_schreibfehler_bleibt_bis_zum_naechsten_erfolg_und_der_wert_im_speicher() {
        let (datei, mut ordner, t0) = mit_probe("schreibgeschuetzt");
        let schreibschutz = |an: bool| {
            let mut rechte = fs::metadata(&datei).unwrap().permissions();
            rechte.set_readonly(an);
            fs::set_permissions(&datei, rechte).unwrap();
        };
        schreibschutz(true);
        ordner.takt(t0);

        ordner.aendern("probe", Feld::Fokus, rot(), t0);
        ordner.takt(t0 + Duration::from_secs(1));

        assert!(ordner.schreibfehler());
        assert_eq!(fs::read_to_string(&datei).unwrap(), PROBE);
        assert_eq!(
            ordner.theme("probe").unwrap().farben.fokus,
            Farbe::rgb(0xAB, 0xCD, 0xEF)
        );
        assert!(!pfad_tmp(&datei).exists());

        schreibschutz(false);
        ordner.takt(t0 + Duration::from_secs(2));
        assert!(!ordner.schreibfehler());
        assert!(fs::read_to_string(&datei).unwrap().contains("#ABCDEF"));
    }

    #[test]
    fn warnungen_nennen_ungueltige_werte_fuer_den_editor() {
        let pfad = testordner("warnungen");
        fs::write(pfad.join("probe.toml"), "fokus = \"#GGG\"\n").unwrap();
        let mut ordner = Themeordner::neu(&pfad);
        ordner.takt(Instant::now());

        let texte: Vec<_> = ordner
            .warnungen("probe")
            .iter()
            .map(Warnung::text)
            .collect();
        assert_eq!(texte, vec!["fokus: \"#GGG\" ist keine Farbe"]);
        assert!(ordner.warnungen("gibt-es-nicht").is_empty());

        ordner.aendern("probe", Feld::Fokus, rot(), Instant::now());
        assert!(
            ordner.warnungen("probe").is_empty(),
            "Änderung ersetzt den Wert"
        );
    }

    #[test]
    fn kopieren_legt_den_ordner_an_und_die_kopie_steht_sofort_in_der_liste() {
        let pfad = testordner("kopie-eingebaut").join("themes");
        let mut ordner = Themeordner::neu(&pfad);
        ordner.takt(Instant::now());

        assert_eq!(
            ordner.kopieren("dunkel", "Dunkel Kopie"),
            Ok("dunkel-kopie".into())
        );

        assert_eq!(
            fs::read_to_string(pfad.join("dunkel-kopie.toml")).unwrap(),
            theme::kopie_eingebaut(&theme::dunkel(), "Dunkel Kopie")
        );
        assert_eq!(ordner.theme("dunkel-kopie").unwrap().name, "Dunkel Kopie");
        assert_eq!(ordner.liste()[0].schluessel, "dunkel-kopie");
        assert!(
            !ordner.takt(Instant::now()),
            "kein Neueinlesen der eigenen Kopie"
        );
    }

    #[test]
    fn kopie_eines_eigenen_themes_aendert_nur_den_namen() {
        let (datei, mut ordner, _) = mit_probe("kopie-eigen");

        assert_eq!(ordner.kopieren("probe", "Probe 2"), Ok("probe-2".into()));

        assert_eq!(
            fs::read_to_string(datei.with_file_name("probe-2.toml")).unwrap(),
            "# Probe\nname = \"Probe 2\"\nfokus = \"#111111\" # rot\n"
        );
    }

    #[test]
    fn kopieren_verweigert_vergebene_namen_und_schluessel() {
        let (datei, mut ordner, t0) = mit_probe("kopie-vergeben");
        fs::write(datei.with_file_name("kaputt.toml"), "name = \n").unwrap();
        ordner.takt(t0);

        for name in ["Probe", "PROBE!", "Kaputt", "hell", "Dunkel", ""] {
            assert_eq!(
                ordner.kopieren("probe", name),
                Err(Kopierfehler::Vergeben),
                "{name:?}"
            );
        }
        assert_eq!(ordner.liste().len(), 2);
    }

    #[test]
    fn bild_uebernehmen_kopiert_und_zaehlt_bei_anderem_inhalt_hoch() {
        let basis = testordner("bild-uebernehmen");
        let pfad = basis.join("themes");
        let ordner = Themeordner::neu(&pfad);
        let bild = |ordnername: &str, inhalt: &[u8]| {
            let datei = basis.join(ordnername).join("Foto.JPG");
            fs::create_dir_all(datei.parent().unwrap()).unwrap();
            fs::write(&datei, inhalt).unwrap();
            datei
        };
        let a = bild("a", b"AAA");
        let b = bild("b", b"BBB");
        let c = bild("c", b"CCC");

        assert_eq!(
            ordner.bild_uebernehmen(&a).unwrap(),
            "Foto.JPG",
            "legt den Ordner an"
        );
        assert_eq!(fs::read(pfad.join("Foto.JPG")).unwrap(), b"AAA");
        assert_eq!(
            ordner.bild_uebernehmen(&a).unwrap(),
            "Foto.JPG",
            "gleicher Inhalt"
        );
        assert_eq!(ordner.bild_uebernehmen(&b).unwrap(), "Foto-2.JPG");
        assert_eq!(ordner.bild_uebernehmen(&c).unwrap(), "Foto-3.JPG");
        assert_eq!(ordner.bild_uebernehmen(&b).unwrap(), "Foto-2.JPG");
        assert_eq!(fs::read(pfad.join("Foto-3.JPG")).unwrap(), b"CCC");

        let im_ordner = pfad.join("Foto-2.JPG");
        assert_eq!(ordner.bild_uebernehmen(&im_ordner).unwrap(), "Foto-2.JPG");
        assert_eq!(fs::read_dir(&pfad).unwrap().count(), 3, "nichts dazu");
    }

    fn pfad_tmp(datei: &Path) -> PathBuf {
        datei.with_extension("toml.tmp")
    }
}
