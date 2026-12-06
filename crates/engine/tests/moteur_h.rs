//! Tests du Moteur H : surfaces (tatami + bordure satin), bandes (satin),
//! anneaux et traits fins.

use std::f64::consts::PI;
use std::io::Cursor;

use broderie_engine::bitmap::BitmapOptions;
use broderie_engine::digitizer::{
    DigitizeRequest, Digitizer, MOTEUR_H_DIGITIZER_ID, MoteurHDigitizer,
};
use broderie_engine::model::{StitchType, is_underlay_fill};
use broderie_engine::presets::{COTON, PFAFF_750};
use image::{ImageFormat, Rgba, RgbaImage};

fn blank(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, 0]))
}

fn png(image: &RgbaImage) -> Vec<u8> {
    let mut bytes = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("PNG de test");
    bytes
}

fn paint_path(image: &mut RgbaImage, points: &[(f64, f64)], radius: i32) {
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        let steps = (length * 2.0).ceil().max(1.0) as i32;
        for step in 0..=steps {
            let t = step as f64 / steps as f64;
            let cx = (a.0 + (b.0 - a.0) * t).round() as i32;
            let cy = (a.1 + (b.1 - a.1) * t).round() as i32;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    if dx * dx + dy * dy <= radius * radius {
                        let x = (cx + dx).clamp(0, image.width() as i32 - 1) as u32;
                        let y = (cy + dy).clamp(0, image.height() as i32 - 1) as u32;
                        image.put_pixel(x, y, Rgba([210, 50, 80, 255]));
                    }
                }
            }
        }
    }
}

fn options(target_width_mm: f64) -> BitmapOptions {
    BitmapOptions {
        target_width_mm,
        ..BitmapOptions::default()
    }
}

fn digitize(image: &RgbaImage, target_width_mm: f64) -> broderie_engine::digitizer::Digitized {
    let bytes = png(image);
    let options = options(target_width_mm);
    MoteurHDigitizer
        .digitize(&DigitizeRequest {
            bytes: &bytes,
            bitmap_options: &options,
            fabric: &COTON,
            machine: &PFAFF_750,
        })
        .expect("numérisation Moteur H")
}

fn count(motif: &broderie_engine::model::Motif, kind: StitchType) -> usize {
    motif
        .stitches
        .iter()
        .filter(|stitch| stitch.stitch_type == kind)
        .count()
}

#[test]
fn identifiant_et_metadata_du_moteur_alternatif() {
    let info = MoteurHDigitizer.info();
    assert_eq!(info.id, MOTEUR_H_DIGITIZER_ID);
    assert!(info.name.contains("Moteur H"));
    assert!(!info.description.is_empty());
}

#[test]
fn surface_large_recue_tatami_et_bordure_satin() {
    let mut image = blank(200, 200);
    for y in 50..150 {
        for x in 50..150 {
            image.put_pixel(x, y, Rgba([210, 40, 60, 255]));
        }
    }
    let digitized = digitize(&image, 100.0);
    assert_eq!(digitized.source, "bitmap");
    assert_eq!(digitized.assignment[0].stitch_type, "fill+satin");
    assert!(
        digitized.assignment[0].reason.contains("bordure satin"),
        "{}",
        digitized.assignment[0].reason
    );

    let satin = count(&digitized.motif, StitchType::Satin);
    let fill = count(&digitized.motif, StitchType::Fill);
    assert!(satin > 100, "satin = {satin}");
    assert!(fill > 100, "fill = {fill}");
    assert!(
        digitized
            .motif
            .stitches
            .iter()
            .filter(|stitch| stitch.stitch_type == StitchType::Fill)
            .all(|stitch| stitch.x > 25.0 && stitch.x < 75.0 && stitch.y > 25.0 && stitch.y < 75.0)
    );
    // La bordure satin doit approcher le contour (25..75 mm).
    let near_edge = digitized.motif.stitches.iter().any(|stitch| {
        stitch.stitch_type == StitchType::Satin && (stitch.x < 27.0 || stitch.x > 73.0)
    });
    assert!(near_edge, "aucune bordure satin près du contour");
}

#[test]
fn bande_etroite_de_vient_une_colonne_satin() {
    let mut image = blank(200, 120);
    for y in 50..60 {
        for x in 20..180 {
            image.put_pixel(x, y, Rgba([40, 120, 200, 255]));
        }
    }
    let digitized = digitize(&image, 100.0);
    assert_eq!(digitized.assignment[0].stitch_type, "satin");
    assert!(count(&digitized.motif, StitchType::Satin) > 20);
    assert_eq!(count(&digitized.motif, StitchType::Fill), 0);
    assert!(!digitized.assignment[0].reason.is_empty());
}

#[test]
fn anneau_fin_reste_satin_et_ne_remplit_pas_le_trou() {
    let mut image = blank(200, 200);
    let center = 100.0_f64;
    for y in 0..200 {
        for x in 0..200 {
            let radius = ((x as f64 - center).powi(2) + (y as f64 - center).powi(2)).sqrt();
            if (70.0..=80.0).contains(&radius) {
                image.put_pixel(x, y, Rgba([240, 170, 40, 255]));
            }
        }
    }
    let digitized = digitize(&image, 100.0);
    assert_eq!(digitized.assignment[0].stitch_type, "satin");
    assert_eq!(count(&digitized.motif, StitchType::Fill), 0);
    // Trou de 70 px = 35 mm : aucun point au centre.
    let inner = 34.0;
    for stitch in &digitized.motif.stitches {
        if stitch.stitch_type == StitchType::Satin {
            let radius = ((stitch.x - 50.0).powi(2) + (stitch.y - 50.0).powi(2)).sqrt();
            assert!(radius >= inner, "point satin dans le trou : {radius}");
        }
    }
}

#[test]
fn trait_tres_fin_reste_un_run_axial() {
    let mut image = blank(200, 80);
    for y in 40..42 {
        for x in 20..180 {
            image.put_pixel(x, y, Rgba([20, 120, 60, 255]));
        }
    }
    let digitized = digitize(&image, 50.0);
    let runs = count(&digitized.motif, StitchType::Run);
    assert!(runs > 10, "run = {runs}");
    assert_eq!(digitized.assignment[0].stitch_type, "run");
    // Un run axial reste au milieu de la bande (0,5 mm de haut).
    for stitch in &digitized.motif.stitches {
        if stitch.stitch_type == StitchType::Run && !is_underlay_fill(stitch) {
            assert!(
                (stitch.y - 10.25).abs() < 1.5,
                "run hors axe : y={}",
                stitch.y
            );
        }
    }
}

#[test]
fn bande_en_u_ne_produit_pas_de_satin_en_travers_du_vide() {
    let mut image = blank(400, 400);
    paint_path(
        &mut image,
        &[(70.0, 60.0), (70.0, 330.0), (330.0, 330.0), (330.0, 60.0)],
        4,
    );
    let digitized = digitize(&image, 100.0);
    assert_eq!(digitized.assignment[0].stitch_type, "satin");
    let satin = count(&digitized.motif, StitchType::Satin);
    assert!(satin > 100, "satin = {satin}");
    for stitch in &digitized.motif.stitches {
        if stitch.stitch_type == StitchType::Satin {
            assert!(
                stitch.length <= PFAFF_750.max_stitch_mm + 1.5,
                "satin trop long : {:.2} mm",
                stitch.length
            );
        }
    }
}

#[test]
fn spirale_fine_ne_produit_pas_de_satin_en_travers_du_vide() {
    let mut image = blank(360, 360);
    let center = 180.0_f64;
    for step in 0..=4000 {
        let t = step as f64 / 4000.0;
        let angle = t * 6.0 * PI;
        let radius = 20.0 + 120.0 * t;
        let cx = center + radius * angle.cos();
        let cy = center + radius * angle.sin();
        for dy in -4i32..=4 {
            for dx in -4i32..=4 {
                if dx * dx + dy * dy <= 16 {
                    let x = (cx.round() as i32 + dx).clamp(0, 359) as u32;
                    let y = (cy.round() as i32 + dy).clamp(0, 359) as u32;
                    image.put_pixel(x, y, Rgba([210, 50, 80, 255]));
                }
            }
        }
    }
    let digitized = digitize(&image, 100.0);
    assert_eq!(digitized.assignment[0].stitch_type, "satin");
    let satin = count(&digitized.motif, StitchType::Satin);
    assert!(satin > 100, "satin = {satin}");
    // Les rails suivent la bande : aucun point ne traverse les spires.
    for stitch in &digitized.motif.stitches {
        if stitch.stitch_type == StitchType::Satin {
            assert!(
                stitch.length <= PFAFF_750.max_stitch_mm + 1.5,
                "satin trop long : {:.2} mm",
                stitch.length
            );
        }
    }
}

#[test]
fn generation_deterministe_et_invariant_respecte() {
    let mut image = blank(160, 160);
    for y in 30..130 {
        for x in 30..80 {
            image.put_pixel(x, y, Rgba([190, 60, 120, 255]));
        }
    }
    let first = digitize(&image, 80.0);
    let second = digitize(&image, 80.0);
    assert_eq!(first.motif.stitches.len(), second.motif.stitches.len());
    assert_eq!(
        first.assignment[0].stitch_type,
        second.assignment[0].stitch_type
    );
    for stitch in &first.motif.stitches {
        assert!(stitch.x.is_finite() && stitch.y.is_finite());
        if matches!(stitch.stitch_type, StitchType::Satin | StitchType::Fill) {
            assert!(stitch.length <= PFAFF_750.max_stitch_mm + 1.5);
        }
    }
}
