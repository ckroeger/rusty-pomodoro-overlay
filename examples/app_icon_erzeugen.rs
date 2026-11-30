//! Erzeugt das App-Icon (SPEC 2.4) als `assets/app-icon.ico` und `assets/app-icon-256.png`.
//! Einmalig ausführen: `cargo run --example app_icon_erzeugen`. Die fertigen Dateien liegen im Repo.
//!
//! Motiv: rostfarbenes Zahnrad mit hellem Zifferblatt, roter Fokus-Torte über 150° und
//! dunklem Zeiger mit Nabe. Ab 32 px die volle Zeichnung, für 16 bis 24 px eine vereinfachte.
//! Alle Maße beziehen sich auf eine Fläche von 256 × 256 (wie die viewBox im Prototyp).

use std::f64::consts::PI;
use std::fs;
use std::io::{self, Cursor, Write};

use vello_cpu::color::{AlphaColor, Srgb};
use vello_cpu::kurbo::{Affine, BezPath, Cap, Circle, Line, Point, Shape as _, Stroke};

const ROST: [u8; 3] = [0xB7, 0x41, 0x0E];
const ZIFFERBLATT: [u8; 3] = [0xF4, 0xED, 0xE6];
const FOKUS: [u8; 3] = [0xE5, 0x53, 0x4B];
const DUNKEL: [u8; 3] = [0x1E, 0x1E, 0x1E];

/// Größen in der `.ico`; bis einschließlich `KLEIN_BIS` die vereinfachte Zeichnung.
const GROESSEN: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 256];
const KLEIN_BIS: u32 = 24;

const MITTE: f64 = 128.0;
/// Winkel der Fokus-Torte und des Zeigers in Grad, 0 = oben, im Uhrzeigersinn.
const TORTE: f64 = 150.0;

fn main() -> io::Result<()> {
    let bilder: Vec<(u32, Vec<u8>)> = GROESSEN
        .iter()
        .map(|&n| (n, zeichnen(n, n <= KLEIN_BIS)))
        .collect();
    let png_256 = png(256, &bilder.last().expect("256 ist dabei").1)?;
    fs::write("assets/app-icon-256.png", &png_256)?;
    fs::write("assets/app-icon.ico", ico(&bilder, &png_256)?)?;
    Ok(())
}

/// Punkt auf dem Kreis um die Mitte, Winkel in Grad (0 = oben, im Uhrzeigersinn).
fn polar(radius: f64, grad: f64) -> Point {
    let w = grad * PI / 180.0;
    Point::new(MITTE + radius * w.sin(), MITTE - radius * w.cos())
}

/// Zahnrad als Vieleck, wie `gear()` im Prototyp.
fn zahnrad(aussen: f64, innen: f64, zaehne: u32) -> BezPath {
    let schritt = 360.0 / f64::from(zaehne);
    let mut pfad = BezPath::new();
    for i in 0..zaehne {
        let a = f64::from(i) * schritt;
        let punkte = [
            (a - schritt * 0.5, innen),
            (a - schritt * 0.22, innen),
            (a - schritt * 0.16, aussen),
            (a + schritt * 0.16, aussen),
            (a + schritt * 0.22, innen),
        ];
        for (grad, radius) in punkte {
            let p = polar(radius, grad);
            if pfad.elements().is_empty() {
                pfad.move_to(p);
            } else {
                pfad.line_to(p);
            }
        }
    }
    pfad.close_path();
    pfad
}

/// Tortenstück von oben bis `TORTE` Grad.
fn torte(radius: f64) -> BezPath {
    let mut pfad = BezPath::new();
    pfad.move_to((MITTE, MITTE));
    pfad.line_to(polar(radius, 0.0));
    // in feinen Schritten statt als Bogen, bei diesen Größen nicht zu unterscheiden
    let schritte = 60;
    for i in 1..=schritte {
        pfad.line_to(polar(radius, TORTE * f64::from(i) / f64::from(schritte)));
    }
    pfad.close_path();
    pfad
}

fn farbe(rgb: [u8; 3]) -> AlphaColor<Srgb> {
    AlphaColor::from_rgb8(rgb[0], rgb[1], rgb[2])
}

/// Rastert das Motiv in `n × n` Pixeln, gibt RGBA (nicht vormultipliziert) zurück.
fn zeichnen(n: u32, klein: bool) -> Vec<u8> {
    let seite = u16::try_from(n).expect("Icon-Größe passt in u16");
    let mut ctx = vello_cpu::RenderContext::new(seite, seite);
    ctx.set_transform(Affine::scale(f64::from(n) / 256.0));
    let kreis = |r: f64| Circle::new((MITTE, MITTE), r).to_path(0.01);

    if klein {
        ctx.set_paint(farbe(ROST));
        ctx.fill_path(&zahnrad(126.0, 98.0, 8));
        ctx.set_paint(farbe(ZIFFERBLATT));
        ctx.fill_path(&kreis(84.0));
        ctx.set_paint(farbe(FOKUS));
        ctx.fill_path(&torte(76.0));
    } else {
        ctx.set_paint(farbe(ROST));
        ctx.fill_path(&zahnrad(124.0, 100.0, 10));
        ctx.set_paint(farbe(ZIFFERBLATT));
        ctx.fill_path(&kreis(82.0));
        ctx.set_paint(farbe(FOKUS));
        ctx.fill_path(&torte(72.0));
        ctx.set_paint(farbe(DUNKEL));
        ctx.set_stroke(Stroke::new(12.0).with_caps(Cap::Round));
        ctx.stroke_path(&Line::new((MITTE, MITTE), polar(64.0, TORTE)).to_path(0.01));
        ctx.fill_path(&kreis(12.0));
    }

    let mut bild = vello_cpu::Pixmap::new(seite, seite);
    ctx.render(&mut bild, &mut vello_cpu::Resources::new());
    bild.take_unpremultiplied()
        .into_iter()
        .flat_map(|p| [p.r, p.g, p.b, p.a])
        .collect()
}

fn png(n: u32, rgba: &[u8]) -> io::Result<Vec<u8>> {
    let bild = image::RgbaImage::from_raw(n, n, rgba.to_vec()).expect("Puffergröße stimmt");
    let mut daten = Cursor::new(Vec::new());
    bild.write_to(&mut daten, image::ImageFormat::Png)
        .map_err(io::Error::other)?;
    Ok(daten.into_inner())
}

/// Ein Bild als 32-bit-BMP für die `.ico`: BITMAPINFOHEADER mit doppelter Höhe,
/// BGRA von unten nach oben, danach die AND-Maske (1 = durchsichtig, Zeilen auf 4 Byte).
fn bmp(n: u32, rgba: &[u8]) -> io::Result<Vec<u8>> {
    let zeile_maske = n.div_ceil(32) * 4;
    let mut d = Vec::new();
    d.write_all(&40u32.to_le_bytes())?;
    d.write_all(&(n as i32).to_le_bytes())?;
    d.write_all(&(2 * n as i32).to_le_bytes())?;
    d.write_all(&1u16.to_le_bytes())?; // Ebenen
    d.write_all(&32u16.to_le_bytes())?; // Bits pro Pixel
    d.write_all(&0u32.to_le_bytes())?; // BI_RGB
    d.write_all(&(n * n * 4 + zeile_maske * n).to_le_bytes())?;
    d.write_all(&[0; 16])?; // Auflösung, Farbtabelle
    let breite = n as usize;
    for y in (0..breite).rev() {
        for px in rgba[y * breite * 4..(y + 1) * breite * 4]
            .as_chunks::<4>()
            .0
        {
            d.write_all(&[px[2], px[1], px[0], px[3]])?;
        }
    }
    for y in (0..breite).rev() {
        let mut zeile = vec![0u8; zeile_maske as usize];
        for x in 0..breite {
            if rgba[(y * breite + x) * 4 + 3] == 0 {
                zeile[x / 8] |= 0x80 >> (x % 8);
            }
        }
        d.write_all(&zeile)?;
    }
    Ok(d)
}

/// `.ico`-Container: 256 als PNG, die übrigen als BMP.
fn ico(bilder: &[(u32, Vec<u8>)], png_256: &[u8]) -> io::Result<Vec<u8>> {
    let daten: Vec<Vec<u8>> = bilder
        .iter()
        .map(|(n, rgba)| {
            if *n == 256 {
                Ok(png_256.to_vec())
            } else {
                bmp(*n, rgba)
            }
        })
        .collect::<io::Result<_>>()?;
    let anzahl = u16::try_from(bilder.len()).expect("wenige Bilder");
    let mut d = Vec::new();
    d.write_all(&0u16.to_le_bytes())?;
    d.write_all(&1u16.to_le_bytes())?; // Typ: Icon
    d.write_all(&anzahl.to_le_bytes())?;
    let mut versatz = 6 + 16 * u32::from(anzahl);
    for ((n, _), inhalt) in bilder.iter().zip(&daten) {
        let kante = if *n == 256 { 0 } else { *n as u8 }; // 0 steht für 256
        d.write_all(&[kante, kante, 0, 0])?;
        d.write_all(&1u16.to_le_bytes())?; // Ebenen
        d.write_all(&32u16.to_le_bytes())?; // Bits pro Pixel
        let laenge = u32::try_from(inhalt.len()).expect("kleine Bilder");
        d.write_all(&laenge.to_le_bytes())?;
        d.write_all(&versatz.to_le_bytes())?;
        versatz += laenge;
    }
    for inhalt in daten {
        d.write_all(&inhalt)?;
    }
    Ok(d)
}
