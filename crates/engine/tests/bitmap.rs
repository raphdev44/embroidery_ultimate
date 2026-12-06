//! Tests de la digitalisation bitmap : segmentation, contours et robustesse.

use std::io::Cursor;

use broderie_engine::assign::assign_artwork;
use broderie_engine::bitmap::{BitmapOptions, parse_bitmap, validate_source_dimensions};
use broderie_engine::presets::COTON;
use image::{ImageFormat, Rgba, RgbaImage};

fn transparent(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, 0]))
}

fn rect(image: &mut RgbaImage, x0: u32, y0: u32, x1: u32, y1: u32, color: [u8; 4]) {
    for y in y0..y1 {
        for x in x0..x1 {
            image.put_pixel(x, y, Rgba(color));
        }
    }
}

fn png(image: RgbaImage) -> Vec<u8> {
    let mut bytes = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("encodage PNG");
    bytes
}

fn area(shape: &broderie_engine::svg::Shape) -> f64 {
    let points = &shape.subpaths[0].points;
    let mut sum = 0.0;
    for index in 0..points.len() {
        let (x1, y1) = points[index];
        let (x2, y2) = points[(index + 1) % points.len()];
        sum += x1 * y2 - x2 * y1;
    }
    (sum / 2.0).abs()
}

fn options(max_colors: u32) -> BitmapOptions {
    BitmapOptions {
        max_colors,
        target_width_mm: 100.0,
        simplify_mm: 0.4,
        min_area_mm2: 1.0,
        ..BitmapOptions::default()
    }
}

#[test]
fn deux_rectangles_produisent_deux_zones_remplies() {
    let mut image = transparent(200, 100);
    rect(&mut image, 20, 10, 80, 90, [220, 40, 60, 255]);
    rect(&mut image, 120, 30, 180, 70, [30, 80, 180, 255]);

    let artwork = parse_bitmap(&png(image), &options(8)).expect("bitmap valide");
    assert_eq!(artwork.source_kind, "PNG");
    assert_eq!(artwork.shapes.len(), 2);
    assert!(artwork.shapes.iter().all(|shape| shape.all_closed()));

    let mut areas: Vec<f64> = artwork.shapes.iter().map(area).collect();
    areas.sort_by(|a, b| b.partial_cmp(a).unwrap());
    assert!((areas[0] - 1200.0).abs() / 1200.0 < 0.20, "{areas:?}");
    assert!((areas[1] - 600.0).abs() / 600.0 < 0.20, "{areas:?}");

    let mut warnings = artwork.warnings.clone();
    let generated = assign_artwork(&artwork.shapes, &COTON, &mut warnings);
    assert_eq!(generated.assignment.len(), 2);
    assert!(
        generated
            .objects
            .iter()
            .filter(|object| !object.stitches.is_empty())
            .count()
            >= 2
    );
    assert!(
        generated
            .assignment
            .iter()
            .all(|assignment| assignment.stitch_type == "fill")
    );
    for object in &generated.objects {
        for stitch in &object.stitches {
            assert!(stitch.x >= 0.0 && stitch.x <= 100.1, "x={}", stitch.x);
            assert!(stitch.y >= 0.0 && stitch.y <= 50.1, "y={}", stitch.y);
        }
    }
}

#[test]
fn degrade_trois_bandes_limite_a_deux_couleurs() {
    let mut image = transparent(150, 50);
    rect(&mut image, 0, 0, 50, 50, [255, 0, 0, 255]);
    rect(&mut image, 50, 0, 100, 50, [0, 255, 0, 255]);
    rect(&mut image, 100, 0, 150, 50, [0, 0, 255, 255]);

    let artwork = parse_bitmap(&png(image), &options(2)).expect("bitmap valide");
    let mut warnings = artwork.warnings.clone();
    let generated = assign_artwork(&artwork.shapes, &COTON, &mut warnings);
    let colors: std::collections::HashSet<u32> = generated
        .assignment
        .iter()
        .map(|assignment| assignment.color_index)
        .collect();
    assert!(colors.len() <= 2, "couleurs={colors:?}");
    assert!(!generated.objects.is_empty());
}

#[test]
fn donut_conserve_le_trou_pour_l_affectation() {
    let mut image = transparent(120, 120);
    for y in 0..120 {
        for x in 0..120 {
            let dx = x as f64 - 60.0;
            let dy = y as f64 - 60.0;
            let distance = dx.hypot(dy);
            if (30.0..=50.0).contains(&distance) {
                image.put_pixel(x, y, Rgba([200, 30, 40, 255]));
            }
        }
    }

    let artwork = parse_bitmap(&png(image), &options(8)).expect("bitmap valide");
    assert!(!artwork.components.is_empty());
    let ring = artwork
        .components
        .iter()
        .max_by(|a, b| a.area_mm2.partial_cmp(&b.area_mm2).unwrap())
        .expect("anneau");
    assert!(
        !ring.holes.is_empty(),
        "le trou doit être transmis à l'affectation"
    );
    assert!(
        artwork
            .warnings
            .iter()
            .all(|warning| !warning.to_lowercase().contains("ne sont pas soustraits")),
        "l'avertissement v1 ne doit plus apparaître : {:?}",
        artwork.warnings
    );
}

#[test]
fn entrees_hostiles_sont_refusees_sans_panique() {
    let options = options(8);
    let error = parse_bitmap(b"ceci n'est pas une image", &options).unwrap_err();
    assert!(error.contains("Format"), "{error}");

    let mut image = transparent(20, 20);
    rect(&mut image, 0, 0, 20, 20, [10, 20, 30, 255]);
    let valid = png(image);
    let truncated = &valid[..valid.len() / 2];
    let error = parse_bitmap(truncated, &options).unwrap_err();
    assert!(
        error.contains("illisible") || error.contains("corrompue"),
        "{error}"
    );

    let error = validate_source_dimensions(8_001, 100).unwrap_err();
    assert!(error.contains("8000"), "{error}");
    let error = validate_source_dimensions(8_000, 8_000).unwrap_err();
    assert!(error.contains("40"), "{error}");
    let error = validate_source_dimensions(0, 10).unwrap_err();
    assert!(error.contains("vide"), "{error}");
}

#[test]
fn options_hors_bornes_sont_refusees() {
    let mut invalid = options(99);
    let error = invalid.validate().unwrap_err();
    assert!(error.contains("couleurs"), "{error}");

    invalid = options(8);
    invalid.target_width_mm = 500.0;
    let error = invalid.validate().unwrap_err();
    assert!(error.contains("largeur"), "{error}");

    invalid = options(8);
    invalid.simplify_mm = 3.0;
    let error = invalid.validate().unwrap_err();
    assert!(error.contains("simplification"), "{error}");
}
