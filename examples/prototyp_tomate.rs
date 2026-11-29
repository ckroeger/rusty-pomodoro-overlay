//! PROTOTYP, Wegwerf-Code (Ticket 12 „Aussehen von Tomate“, nur auf Branch
//! `prototype/12-aussehen-tomate`).
//!
//! Drei Entwürfe für das Beispiel-Theme *Tomate* als echte Theme-Dateien mit Muster-PNG,
//! geschrieben in den Theme-Ordner der laufenden v1, dazu ein Vorschaubogen für Tray-Zeichen.
//!
//! `cargo run --example prototyp_tomate`

use std::path::{Path, PathBuf};

use vello_cpu::color::{AlphaColor, Srgb};
use vello_cpu::kurbo::{Affine, BezPath, Ellipse, Point, Rect, Shape as _};

const B: u16 = 480;
const H: u16 = 240;

fn farbe(hex: u32) -> AlphaColor<Srgb> {
    AlphaColor::from_rgba8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255)
}

/// Kleiner Pseudo-Zufall, damit die Muster bei jedem Lauf gleich sind.
struct Zufall(u64);
impl Zufall {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % 10_000) as f64 / 10_000.0
    }
}

fn speichern(ctx: &mut vello_cpu::RenderContext, pfad: &Path) -> u64 {
    let mut bild = vello_cpu::Pixmap::new(B, H);
    ctx.render(&mut bild, &mut vello_cpu::Resources::new());
    let rgb: Vec<u8> = bild
        .data_as_u8_slice()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect();
    let datei = std::fs::File::create(pfad).unwrap();
    let enc = image::codecs::png::PngEncoder::new_with_quality(
        std::io::BufWriter::new(datei),
        image::codecs::png::CompressionType::Best,
        image::codecs::png::FilterType::Adaptive,
    );
    image::ImageEncoder::write_image(enc, &rgb, B.into(), H.into(), image::ExtendedColorType::Rgb8)
        .unwrap();
    std::fs::metadata(pfad).unwrap().len()
}

fn neu(grund: u32) -> vello_cpu::RenderContext {
    let mut ctx = vello_cpu::RenderContext::new(B, H);
    ctx.set_paint(farbe(grund));
    ctx.fill_path(&Rect::new(0.0, 0.0, B.into(), H.into()).to_path(0.1));
    ctx
}

/// A „Sauce“: dunkles Tomatenrot, verstreute Tomatenkerne.
fn muster_a(pfad: &Path) -> u64 {
    let mut ctx = neu(0x2A1613);
    let mut z = Zufall(0x9E37_79B9_7F4A_7C15);
    ctx.set_paint(farbe(0x3A201B));
    for _ in 0..70 {
        let (x, y) = (z.f() * f64::from(B), z.f() * f64::from(H));
        let winkel = z.f() * std::f64::consts::TAU;
        let groesse = 3.0 + z.f() * 2.5;
        let kern = Ellipse::new(Point::ZERO, (groesse * 1.6, groesse), 0.0);
        ctx.set_transform(Affine::translate((x, y)) * Affine::rotate(winkel));
        ctx.fill_path(&kern.to_path(0.05));
    }
    speichern(&mut ctx, pfad)
}

/// B „Küchentuch“: helles Creme mit blassem Vichy-Karo.
fn muster_b(pfad: &Path) -> u64 {
    let mut ctx = neu(0xFBF3E8);
    let feld = 24.0;
    ctx.set_paint(AlphaColor::from_rgba8(0xD8, 0x5A, 0x48, 0x22));
    let mut x = 0.0;
    while x < f64::from(B) {
        ctx.fill_path(&Rect::new(x, 0.0, x + feld, H.into()).to_path(0.1));
        x += feld * 2.0;
    }
    let mut y = 0.0;
    while y < f64::from(H) {
        ctx.fill_path(&Rect::new(0.0, y, B.into(), y + feld).to_path(0.1));
        y += feld * 2.0;
    }
    speichern(&mut ctx, pfad)
}

/// C „Beet“: dunkles Blattgrün mit Blattranken.
fn muster_c(pfad: &Path) -> u64 {
    let mut ctx = neu(0x13221A);
    let mut z = Zufall(0x2545_F491_4F6C_DD1D);
    let blatt = {
        let mut p = BezPath::new();
        p.move_to((0.0, 0.0));
        p.quad_to((9.0, -7.0), (22.0, 0.0));
        p.quad_to((9.0, 7.0), (0.0, 0.0));
        p
    };
    for i in 0..4 {
        // Ranke als Wellenlinie, Blätter abwechselnd oben und unten
        let grundlinie = 30.0 + f64::from(i) * 60.0;
        let mut ranke = BezPath::new();
        ranke.move_to((0.0, grundlinie));
        let mut x = 0.0;
        while x < f64::from(B) {
            ranke.quad_to((x + 30.0, grundlinie - 12.0), (x + 60.0, grundlinie));
            ranke.quad_to((x + 90.0, grundlinie + 12.0), (x + 120.0, grundlinie));
            x += 120.0;
        }
        ctx.set_transform(Affine::IDENTITY);
        ctx.set_paint(farbe(0x1C3024));
        ctx.set_stroke(vello_cpu::kurbo::Stroke::new(1.5));
        ctx.stroke_path(&ranke);
        let mut x = 15.0 + z.f() * 20.0;
        let mut oben = i % 2 == 0;
        while x < f64::from(B) {
            let winkel = if oben { -0.9 } else { 0.9 } + (z.f() - 0.5) * 0.5;
            let skala = 0.8 + z.f() * 0.5;
            ctx.set_transform(
                Affine::translate((x, grundlinie)) * Affine::rotate(winkel) * Affine::scale(skala),
            );
            ctx.set_paint(farbe(0x1F3628));
            ctx.fill_path(&blatt);
            oben = !oben;
            x += 28.0 + z.f() * 18.0;
        }
    }
    speichern(&mut ctx, pfad)
}

struct Entwurf {
    schluessel: &'static str,
    toml: &'static str,
    muster: fn(&Path) -> u64,
}

const ENTWUERFE: [Entwurf; 3] = [
    Entwurf {
        schluessel: "tomate_a",
        muster: muster_a,
        toml: r##"# PROTOTYP Entwurf A „Sauce“
name = "Tomate A (Sauce)"
schrift = "inter"
bild = "tomate_a.png"
tray_zeichen = "🍅"
fokus = "#FF5A3C"
kurze_pause = "#6DBE45"
lange_pause = "#F2B33D"
hintergrund = "#2A1613E0"
vordergrund = "#FFF1E6"
gedaempft = "#6B4A42"
"##,
    },
    Entwurf {
        schluessel: "tomate_b",
        muster: muster_b,
        toml: r##"# PROTOTYP Entwurf B „Küchentuch“
name = "Tomate B (Küchentuch)"
schrift = "ubuntu"
bild = "tomate_b.png"
tray_zeichen = "🍅"
fokus = "#D7322A"
kurze_pause = "#3E8E2F"
lange_pause = "#2F6FA8"
hintergrund = "#FBF3E8E6"
vordergrund = "#3A1F1A"
gedaempft = "#D8BFB4"
"##,
    },
    Entwurf {
        schluessel: "tomate_c",
        muster: muster_c,
        toml: r##"# PROTOTYP Entwurf C „Beet“
name = "Tomate C (Beet)"
schrift = "jetbrains_mono"
bild = "tomate_c.png"
tray_zeichen = "🍅"
fokus = "#F2553A"
kurze_pause = "#8BD45B"
lange_pause = "#E8C547"
hintergrund = "#13221AD9"
vordergrund = "#EAF5E4"
gedaempft = "#3F5A47"
"##,
    },
];

// --- Vorschaubogen Tray-Zeichen (Kopie aus src/grafik.rs, gekürzt) ---

struct Stift<'a>(&'a mut BezPath);
impl skrifa::outline::OutlinePen for Stift<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to((f64::from(x), -f64::from(y)));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to((f64::from(x), -f64::from(y)));
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.0
            .quad_to((f64::from(a), -f64::from(b)), (f64::from(x), -f64::from(y)));
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.0.curve_to(
            (f64::from(a), -f64::from(b)),
            (f64::from(c), -f64::from(d)),
            (f64::from(x), -f64::from(y)),
        );
    }
    fn close(&mut self) {
        self.0.close_path();
    }
}

fn glyphe(schrift: &[u8], zeichen: char, n: u32) -> Option<Vec<u8>> {
    use skrifa::MetadataProvider as _;
    let font = skrifa::FontRef::new(schrift).ok()?;
    let id = font.charmap().map(zeichen)?;
    let kontur = font.outline_glyphs().get(id)?;
    let mut pfad = BezPath::new();
    let e = skrifa::outline::DrawSettings::unhinted(
        skrifa::instance::Size::unscaled(),
        skrifa::instance::LocationRef::default(),
    );
    kontur.draw(e, &mut Stift(&mut pfad)).ok()?;
    let u = pfad.bounding_box();
    if u.width() <= 0.0 || u.height() <= 0.0 {
        return None;
    }
    let nf = f64::from(n);
    let s = ((nf - 2.0) / u.width()).min((nf - 2.0) / u.height());
    let v = ((nf - u.width() * s) / 2.0, (nf - u.height() * s) / 2.0);
    let seite = n as u16;
    let mut ctx = vello_cpu::RenderContext::new(seite, seite);
    ctx.set_transform(Affine::translate(v) * Affine::scale(s) * Affine::translate((-u.x0, -u.y0)));
    ctx.set_paint(vello_cpu::color::OpaqueColor::<Srgb>::WHITE);
    ctx.fill_path(&pfad);
    let mut bild = vello_cpu::Pixmap::new(seite, seite);
    ctx.render(&mut bild, &mut vello_cpu::Resources::new());
    let m: Vec<u8> = bild.data_as_u8_slice().as_chunks::<4>().0.iter().map(|p| p[3]).collect();
    m.iter().any(|&a| a > 0).then_some(m)
}

fn kreis(n: u32) -> Vec<u8> {
    let m = f64::from(n) / 2.0;
    (0..n * n)
        .map(|i| {
            let x = f64::from(i % n) + 0.5 - m;
            let y = f64::from(i / n) + 0.5 - m;
            ((m - 0.5 - x.hypot(y)).clamp(0.0, 1.0) * 255.0) as u8
        })
        .collect()
}

fn trayvorschau(ziel: &Path) {
    let windows = std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into());
    let fonts = Path::new(&windows).join("Fonts");
    let schriften: Vec<Vec<u8>> = ["seguisym.ttf", "seguiemj.ttf"]
        .iter()
        .filter_map(|d| std::fs::read(fonts.join(d)).ok())
        .collect();
    let kandidaten = ['●', '🍅', '🍎', '🍒', '♥', '⏱', '⏲', '🌱', '✿', '❀', '☘', '🥫'];
    let groessen = [16u32, 20, 24, 32];
    let zoom = 6u32;
    // je Zeichen: 4 Größen × (normal, gedimmt) auf dunkler und heller Taskleiste, plus 1:1
    let zelle = 34 * zoom;
    let spalten = groessen.len() as u32 * 2;
    let breite = spalten * zelle + 200;
    let hoehe = kandidaten.len() as u32 * zelle * 2;
    let mut bild = image::RgbImage::new(breite, hoehe);
    let fokus = [0xFFu8, 0x5A, 0x3C];
    for (zi, &z) in kandidaten.iter().enumerate() {
        for (hell, grund) in [(false, [0x20u8, 0x20, 0x20]), (true, [0xEE, 0xEE, 0xEE])] {
            let y0 = (zi as u32 * 2 + u32::from(hell)) * zelle;
            for y in y0..y0 + zelle {
                for x in 0..breite {
                    bild.put_pixel(x, y, image::Rgb(grund));
                }
            }
            for (gi, &n) in groessen.iter().enumerate() {
                let maske = schriften
                    .iter()
                    .find_map(|s| glyphe(s, z, n))
                    .unwrap_or_else(|| kreis(n));
                for gedimmt in [false, true] {
                    let f = if gedimmt {
                        // gedimmt: 50 % zum Hintergrund von Entwurf A
                        [0x94, 0x38, 0x28]
                    } else {
                        fokus
                    };
                    let x0 = (gi as u32 * 2 + u32::from(gedimmt)) * zelle + zoom;
                    for py in 0..n {
                        for px in 0..n {
                            let a = f32::from(maske[(py * n + px) as usize]) / 255.0;
                            let c = std::array::from_fn::<u8, 3, _>(|k| {
                                (f32::from(f[k]) * a + f32::from(grund[k]) * (1.0 - a)) as u8
                            });
                            for dy in 0..zoom {
                                for dx in 0..zoom {
                                    bild.put_pixel(
                                        x0 + px * zoom + dx,
                                        y0 + zoom + py * zoom + dy,
                                        image::Rgb(c),
                                    );
                                }
                            }
                            // 1:1 rechts am Rand
                            if !gedimmt {
                                let xr = spalten * zelle + 10 + gi as u32 * 40;
                                bild.put_pixel(xr + px, y0 + zoom + py, image::Rgb(c));
                            }
                        }
                    }
                }
            }
        }
    }
    bild.save(ziel).unwrap();
}

fn main() {
    let home = PathBuf::from(std::env::var_os("USERPROFILE").unwrap());
    let themes = home.join(".rusty_pomodoro_overlay").join("themes");
    std::fs::create_dir_all(&themes).unwrap();
    let hier = PathBuf::from("prototyp-tomate");
    std::fs::create_dir_all(&hier).unwrap();
    for e in &ENTWUERFE {
        let png = hier.join(format!("{}.png", e.schluessel));
        let groesse = (e.muster)(&png);
        let toml = hier.join(format!("{}.toml", e.schluessel));
        std::fs::write(&toml, e.toml).unwrap();
        std::fs::copy(&png, themes.join(png.file_name().unwrap())).unwrap();
        std::fs::copy(&toml, themes.join(toml.file_name().unwrap())).unwrap();
        println!("{}: PNG {} Byte", e.schluessel, groesse);
    }
    trayvorschau(&hier.join("tray-vorschau.png"));
    println!("Theme-Ordner: {}", themes.display());
}
