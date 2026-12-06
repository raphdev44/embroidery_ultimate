//! Tests de la digitalisation bitmap v3 (BL-502).
//!
//! Fixtures synthétiques construites en code : mode auto zones/lignes, retrait
//! de fond (portée résolue, résumé, garde-fou), classification locale par
//! squelette, fill à trous avec sauts explicites, invariant de génération.

use std::io::Cursor;

use broderie_engine::assign_bitmap::{assign_bitmap, enforce_stitch_invariant};
use broderie_engine::bitmap::{
    BackgroundMode, BackgroundScope, BitmapArtwork, BitmapOptions, DigitizeMode, parse_bitmap,
    validate_source_dimensions,
};
use broderie_engine::model::{Point, Stitch, StitchObject, StitchType, is_underlay_fill};
use broderie_engine::presets::COTON;
use image::{ImageFormat, Rgba, RgbaImage};

fn blank(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, 0]))
}

fn opaque(width: u32, height: u32, color: [u8; 4]) -> RgbaImage {
    RgbaImage::from_pixel(width, height, Rgba(color))
}

fn rect(image: &mut RgbaImage, x0: u32, y0: u32, x1: u32, y1: u32, color: [u8; 4]) {
    for y in y0..y1 {
        for x in x0..x1 {
            image.put_pixel(x, y, Rgba(color));
        }
    }
}

fn rotated_rect(
    image: &mut RgbaImage,
    cx: f64,
    cy: f64,
    half_w: f64,
    half_h: f64,
    angle_deg: f64,
    color: [u8; 4],
) {
    let (sin, cos) = angle_deg.to_radians().sin_cos();
    for y in 0..image.height() {
        for x in 0..image.width() {
            let dx = x as f64 + 0.5 - cx;
            let dy = y as f64 + 0.5 - cy;
            let u = dx * cos + dy * sin;
            let v = -dx * sin + dy * cos;
            if u.abs() <= half_w && v.abs() <= half_h {
                image.put_pixel(x, y, Rgba(color));
            }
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

fn options() -> BitmapOptions {
    BitmapOptions {
        target_width_mm: 100.0,
        simplify_mm: 0.4,
        digitize_mode: DigitizeMode::Zones,
        ..BitmapOptions::default()
    }
}

fn auto_options() -> BitmapOptions {
    BitmapOptions {
        target_width_mm: 100.0,
        simplify_mm: 0.4,
        ..BitmapOptions::default()
    }
}

fn analyze(image: RgbaImage, options: &BitmapOptions) -> BitmapArtwork {
    parse_bitmap(&png(image), options).expect("image valide")
}

struct Generated {
    objects: Vec<StitchObject>,
    assignment: Vec<broderie_engine::assign::Assignment>,
    warnings: Vec<String>,
}

fn generate(artwork: &BitmapArtwork, satin_limit: f64) -> Generated {
    let mut warnings = artwork.warnings.clone();
    let generated = assign_bitmap(artwork, &COTON, &mut warnings, satin_limit);
    Generated {
        objects: generated.objects,
        assignment: generated.assignment,
        warnings,
    }
}

fn all_stitches(generated: &Generated) -> Vec<Stitch> {
    generated
        .objects
        .iter()
        .flat_map(|object| object.stitches.iter().cloned())
        .collect()
}

fn points_of(generated: &Generated, filter: impl Fn(&Stitch) -> bool) -> Vec<Point> {
    all_stitches(generated)
        .into_iter()
        .filter(|stitch| filter(stitch))
        .map(|stitch| (stitch.x, stitch.y))
        .collect()
}

fn fill_points(generated: &Generated) -> Vec<Point> {
    points_of(generated, |stitch| {
        stitch.stitch_type == StitchType::Fill && !is_underlay_fill(stitch)
    })
}

fn satin_points(generated: &Generated) -> Vec<Point> {
    points_of(generated, |stitch| stitch.stitch_type == StitchType::Satin)
}

fn run_points(generated: &Generated) -> Vec<Point> {
    points_of(generated, |stitch| stitch.stitch_type == StitchType::Run)
}

fn pca_angle(points: &[Point]) -> f64 {
    let n = points.len() as f64;
    let mean_x = points.iter().map(|p| p.0).sum::<f64>() / n;
    let mean_y = points.iter().map(|p| p.1).sum::<f64>() / n;
    let (mut cxx, mut cyy, mut cxy) = (0.0, 0.0, 0.0);
    for point in points {
        let dx = point.0 - mean_x;
        let dy = point.1 - mean_y;
        cxx += dx * dx;
        cyy += dy * dy;
        cxy += dx * dy;
    }
    let mut angle = 0.5 * (2.0 * cxy).atan2(cxx - cyy).to_degrees();
    while angle < 0.0 {
        angle += 180.0;
    }
    angle % 180.0
}

fn angle_difference(a: f64, b: f64) -> f64 {
    let mut diff = (a - b).abs() % 180.0;
    if diff > 90.0 {
        diff = 180.0 - diff;
    }
    diff
}

// --- Mode de digitalisation ------------------------------------------------

#[test]
fn mode_auto_resout_lignes_sur_dessin_quasi_monochrome() {
    let mut image = opaque(300, 300, [255, 255, 255, 255]);
    // Anneau noir épais : image quasi monochrome (écart de canaux nul).
    for y in 40..260u32 {
        for x in 40..260u32 {
            let inside = (60..240).contains(&x) && (60..240).contains(&y);
            if !inside {
                image.put_pixel(x, y, Rgba([0, 0, 0, 255]));
            }
        }
    }
    let artwork = analyze(image, &auto_options());
    assert_eq!(artwork.digitize_mode, DigitizeMode::Lines);
    assert_eq!(artwork.background_removal.scope, BackgroundScope::All);
    assert!(!artwork.components.is_empty(), "{:?}", artwork.warnings);
}

#[test]
fn mode_auto_resout_zones_sur_image_multicolore() {
    let mut image = blank(440, 440);
    rect(&mut image, 20, 20, 220, 220, [220, 40, 60, 255]);
    rect(&mut image, 220, 20, 420, 220, [30, 180, 90, 255]);
    rect(&mut image, 20, 220, 220, 420, [40, 80, 200, 255]);
    rect(&mut image, 220, 220, 420, 420, [240, 200, 40, 255]);
    let artwork = analyze(image, &auto_options());
    assert_eq!(artwork.digitize_mode, DigitizeMode::Zones);
    assert_eq!(artwork.components.len(), 4, "{:?}", artwork.warnings);
}

#[test]
fn mode_auto_deux_couleurs_resout_lignes() {
    let mut image = blank(200, 100);
    rect(&mut image, 20, 10, 80, 90, [220, 40, 60, 255]);
    rect(&mut image, 120, 30, 180, 70, [30, 80, 180, 255]);
    let artwork = analyze(image, &auto_options());
    assert_eq!(artwork.digitize_mode, DigitizeMode::Lines);
}

// --- Retrait du fond -------------------------------------------------------

#[test]
fn fond_auto_indique_couleur_portee_et_part_retiree() {
    let mut image = opaque(200, 200, [51, 102, 153, 255]);
    rect(&mut image, 70, 70, 130, 130, [220, 40, 60, 255]);

    let artwork = analyze(image.clone(), &options());
    let removal = &artwork.background_removal;
    assert_eq!(removal.mode, BackgroundMode::AutoBorders);
    assert_eq!(removal.scope, BackgroundScope::Connected);
    assert_eq!(removal.color, Some([51, 102, 153]));
    assert!(
        (removal.removed_fraction - 0.91).abs() < 0.03,
        "{:.3}",
        removal.removed_fraction
    );
    assert!(
        artwork
            .warnings
            .iter()
            .any(|w| w.starts_with("Fond retiré")),
        "{:?}",
        artwork.warnings
    );

    // En mode lignes, la portée par défaut bascule sur « toutes zones ».
    let mut lines = options();
    lines.digitize_mode = DigitizeMode::Lines;
    let line_artwork = analyze(image, &lines);
    assert_eq!(line_artwork.background_removal.scope, BackgroundScope::All);
}

#[test]
fn fond_presque_tout_retire_est_signale_sans_echouer() {
    let mut image = opaque(200, 200, [51, 102, 153, 255]);
    rect(&mut image, 80, 80, 120, 120, [220, 40, 60, 255]);
    let artwork = analyze(image, &options());
    assert!(artwork.background_removal.removed_fraction > 0.95);
    assert!(
        artwork
            .warnings
            .iter()
            .any(|warning| warning.contains("Presque tout a été retiré")),
        "{:?}",
        artwork.warnings
    );
    assert_eq!(artwork.components.len(), 1, "{:?}", artwork.warnings);
}

#[test]
fn fond_interieur_est_retire_par_couleur_explicite_et_scope_all() {
    let mut image = blank(200, 200);
    for y in 0..200 {
        for x in 0..200 {
            let dx = x as f64 + 0.5 - 100.0;
            let dy = y as f64 + 0.5 - 100.0;
            let radius = dx.hypot(dy);
            if radius < 60.0 {
                image.put_pixel(x, y, Rgba([221, 170, 204, 255]));
            } else if radius <= 80.0 {
                image.put_pixel(x, y, Rgba([20, 40, 90, 255]));
            }
        }
    }

    let mut settings = options();
    settings.background_mode = BackgroundMode::Color;
    settings.background_color = Some([221, 170, 204]);
    settings.background_scope = Some(BackgroundScope::All);
    settings.background_tolerance = 24.0;

    let artwork = analyze(image, &settings);
    assert_eq!(artwork.components.len(), 1, "{:?}", artwork.warnings);
    assert_eq!(artwork.background_removal.color, Some([221, 170, 204]));
    let generated = generate(&artwork, 5.0);
    let scale = 100.0 / 200.0;
    let center = 100.0 * scale;
    let inner_mm = 60.0 * scale;
    for (x, y) in fill_points(&generated) {
        let radius = ((x - center).powi(2) + (y - center).powi(2)).sqrt();
        assert!(
            radius > inner_mm - 1.0,
            "point dans le fond intérieur : {radius}"
        );
    }
    for (x, y) in satin_points(&generated) {
        let radius = ((x - center).powi(2) + (y - center).powi(2)).sqrt();
        assert!(
            radius >= inner_mm - 1.0 && radius <= 80.0 * scale + 1.0,
            "satin hors de l'anneau : {radius}"
        );
    }
}

#[test]
fn exclude_colors_retire_le_cluster_vise() {
    let mut image = blank(200, 100);
    rect(&mut image, 10, 10, 80, 90, [220, 40, 60, 255]);
    rect(&mut image, 110, 10, 190, 90, [0, 255, 0, 255]);

    let mut settings = options();
    settings.exclude_colors = vec![[0, 255, 0]];
    let artwork = analyze(image, &settings);
    assert_eq!(artwork.components.len(), 1, "{:?}", artwork.warnings);
    let component = &artwork.components[0];
    assert!(
        component.color[0] > 150 && component.color[1] < 120,
        "{:?}",
        component.color
    );
}

// --- Classification locale ------------------------------------------------

#[test]
fn anneau_fin_en_satin_sans_fill_dans_le_trou() {
    let mut image = blank(120, 120);
    for y in 0..120 {
        for x in 0..120 {
            let dx = x as f64 + 0.5 - 60.0;
            let dy = y as f64 + 0.5 - 60.0;
            let radius = dx.hypot(dy);
            if (45.0..=50.0).contains(&radius) {
                image.put_pixel(x, y, Rgba([200, 30, 40, 255]));
            }
        }
    }

    let artwork = analyze(image, &options());
    let ring = &artwork.components[0];
    assert!(!ring.holes.is_empty(), "le trou doit être soustrait");
    let generated = generate(&artwork, 5.0);
    assert_eq!(generated.assignment[0].stitch_type, "satin");

    let scale = 100.0 / 120.0;
    let center = 60.0 * scale;
    let inner_mm = 45.0 * scale;
    let outer_mm = 50.0 * scale;
    for (x, y) in fill_points(&generated) {
        let radius = ((x - center).powi(2) + (y - center).powi(2)).sqrt();
        assert!(radius > inner_mm, "point de fill dans le trou : {radius}");
    }
    let satins = satin_points(&generated);
    assert!(satins.len() > 100);
    for (x, y) in &satins {
        let radius = ((x - center).powi(2) + (y - center).powi(2)).sqrt();
        assert!(
            radius <= outer_mm + 1.0 && radius >= inner_mm - 1.0,
            "point satin hors de l'anneau : {radius}"
        );
    }
    // Aucun segment satin ne traverse les coins vides de la boîte englobante.
    for pair in satins.windows(2) {
        let middle = ((pair[0].0 + pair[1].0) / 2.0, (pair[0].1 + pair[1].1) / 2.0);
        let radius = ((middle.0 - center).powi(2) + (middle.1 - center).powi(2)).sqrt();
        assert!(
            radius >= inner_mm - 1.0 && radius <= outer_mm + 1.0,
            "segment satin dans un coin vide : {radius}"
        );
    }
    // Chaque segment satin reste dans la largeur locale + 1,5 mm.
    for pair in satins.windows(2) {
        let width = (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1);
        assert!(width <= ring.thickness_mm + 1.5, "largeur satin {width}");
    }
}

#[test]
fn petale_diagonal_en_satin_sur_son_axe_et_largeur_bornee() {
    let mut image = blank(400, 400);
    rotated_rect(
        &mut image,
        200.0,
        200.0,
        40.0,
        4.0,
        30.0,
        [230, 80, 140, 255],
    );
    let artwork = analyze(image, &options());
    let petal = &artwork.components[0];
    let generated = generate(&artwork, 5.0);
    assert_eq!(generated.assignment[0].stitch_type, "satin");
    let satins = satin_points(&generated);
    let angle = pca_angle(&satins);
    assert!(
        angle_difference(angle, 30.0) < 10.0,
        "angle satin {angle} au lieu de 30"
    );
    let scale = 100.0 / 400.0;
    let (sin, cos) = 30.0f64.to_radians().sin_cos();
    for (x, y) in &satins {
        let dx = x - 200.0 * scale;
        let dy = y - 200.0 * scale;
        let u = dx * cos + dy * sin;
        let v = -dx * sin + dy * cos;
        assert!(u.abs() <= 40.0 * scale + 1.0, "u={u}");
        assert!(v.abs() <= 4.0 * scale + 1.0, "v={v}");
    }
    for pair in satins.windows(2) {
        let width = (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1);
        assert!(
            width <= petal.thickness_mm + 1.5,
            "largeur satin {width} > {} + 1,5",
            petal.thickness_mm
        );
    }
}

#[test]
fn fill_epais_incline_suit_l_angle_principal() {
    let mut image = blank(400, 400);
    rotated_rect(
        &mut image,
        200.0,
        200.0,
        40.0,
        15.0,
        30.0,
        [60, 160, 90, 255],
    );
    let artwork = analyze(image, &options());
    let generated = generate(&artwork, 5.0);
    assert_eq!(generated.assignment[0].stitch_type, "fill");
    let fills = fill_points(&generated);
    assert!(fills.len() > 50);
    let angle = pca_angle(&fills);
    assert!(
        angle_difference(angle, 30.0) < 10.0,
        "angle de fill {angle} au lieu de 30"
    );
}

#[test]
fn trait_fin_courbe_pique_sur_l_axe_median() {
    let mut image = blank(600, 600);
    for y in 0..600u32 {
        for x in 0..600u32 {
            let dx = x as f64 + 0.5 - 300.0;
            let dy = y as f64 + 0.5 - 300.0;
            let radius = dx.hypot(dy);
            let angle = dy.atan2(dx);
            if (240.0..=244.0).contains(&radius) && angle.abs() <= 1.6 {
                image.put_pixel(x, y, Rgba([30, 60, 200, 255]));
            }
        }
    }
    let artwork = analyze(image, &options());
    assert_eq!(generated_kind(&artwork), "run");
    let generated = generate(&artwork, 5.0);
    let runs = run_points(&generated);
    assert!(runs.len() > 20);
    for (x, y) in &runs {
        let radius =
            ((x - 300.0 * (100.0 / 600.0)).powi(2) + (y - 300.0 * (100.0 / 600.0)).powi(2)).sqrt();
        assert!(
            radius >= 240.2 * (100.0 / 600.0) && radius <= 243.8 * (100.0 / 600.0),
            "point de run sur le périmètre : r={radius}"
        );
    }
    // Aucun segment de run ne dépasse 2 mm.
    let mut previous: Option<Point> = None;
    for stitch in all_stitches(&generated) {
        if stitch.stitch_type != StitchType::Run {
            previous = None;
            continue;
        }
        if let Some(last) = previous {
            let gap = (stitch.x - last.0).hypot(stitch.y - last.1);
            assert!(gap <= 2.01, "espacement de run {gap}");
        }
        previous = Some((stitch.x, stitch.y));
    }
}

fn generated_kind(artwork: &BitmapArtwork) -> &'static str {
    match artwork.components[0].thickness_mm {
        thickness if thickness <= 0.9 => "run",
        _ => "autre",
    }
}

#[test]
fn fond_thick_avec_trou_insere_des_sauts_explicites() {
    let mut image = blank(200, 200);
    for y in 0..200 {
        for x in 0..200 {
            let dx = x as f64 + 0.5 - 100.0;
            let dy = y as f64 + 0.5 - 100.0;
            let radius = dx.hypot(dy);
            if (20.0..=60.0).contains(&radius) {
                image.put_pixel(x, y, Rgba([60, 160, 90, 255]));
            }
        }
    }

    let artwork = analyze(image, &options());
    let ring = &artwork.components[0];
    assert!(!ring.holes.is_empty());
    let generated = generate(&artwork, 5.0);
    assert_eq!(generated.assignment[0].stitch_type, "fill");
    let stitches = all_stitches(&generated);
    assert!(
        stitches
            .iter()
            .any(|stitch| stitch.stitch_type == StitchType::Jump),
        "un saut explicite est attendu entre les intervalles du trou"
    );

    let scale = 100.0 / 200.0;
    let center = 100.0 * scale;
    let inner_mm = 20.0 * scale;
    for (x, y) in fill_points(&generated) {
        let radius = ((x - center).powi(2) + (y - center).powi(2)).sqrt();
        assert!(radius > inner_mm - 0.5, "fill dans le trou : {radius}");
    }
    for pair in stitches.windows(2) {
        if pair[0].stitch_type == StitchType::Fill && pair[1].stitch_type == StitchType::Fill {
            let gap = (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
            assert!(gap <= 3.5, "segment fill non déclaré de {gap} mm");
        }
    }
}

// --- Modes lignes et formes mixtes ---------------------------------------

#[test]
fn mode_lignes_produit_run_et_satin_borne_sans_fill_global() {
    let mut image = blank(300, 200);
    rect(&mut image, 20, 100, 280, 102, [40, 40, 40, 255]);
    rect(&mut image, 130, 70, 190, 130, [40, 40, 40, 255]);

    let mut settings = options();
    settings.digitize_mode = DigitizeMode::Lines;
    let artwork = analyze(image, &settings);
    assert_eq!(artwork.digitize_mode, DigitizeMode::Lines);
    let generated = generate(&artwork, 5.0);

    let names: Vec<&str> = generated
        .objects
        .iter()
        .map(|object| object.name.as_str())
        .collect();
    assert!(names.iter().any(|name| name.contains("run")), "{names:?}");
    assert!(names.iter().any(|name| name.contains("satin")), "{names:?}");
    assert!(
        !names.iter().any(|name| name.contains("fill")),
        "aucun fill global en mode lignes : {names:?}"
    );
    assert!(
        generated
            .warnings
            .iter()
            .any(|warning| warning.contains("satin borné")),
        "{:?}",
        generated.warnings
    );
    assert!(!run_points(&generated).is_empty());
    for object in &generated.objects {
        let satins: Vec<&Stitch> = object
            .stitches
            .iter()
            .filter(|stitch| stitch.stitch_type == StitchType::Satin)
            .collect();
        for pair in satins.windows(2) {
            let width = (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
            assert!(width <= 5.0 + 0.4 + 1.0, "largeur satin {width}");
        }
    }
}

#[test]
fn zones_forme_mixte_decoupee_en_troncons_de_squelette() {
    let mut image = blank(300, 200);
    rect(&mut image, 20, 150, 220, 152, [40, 40, 40, 255]);
    rect(&mut image, 220, 128, 244, 176, [40, 40, 40, 255]);

    let artwork = analyze(image, &options());
    let generated = generate(&artwork, 5.0);
    assert!(
        generated.assignment[0].reason.contains("tronçons"),
        "{}",
        generated.assignment[0].reason
    );
    let names: Vec<&str> = generated
        .objects
        .iter()
        .map(|object| object.name.as_str())
        .collect();
    assert!(
        names.iter().any(|name| name.contains("run-troncon")),
        "{names:?} — {:?}",
        generated.warnings
    );
    assert!(
        names.iter().any(|name| name.contains("satin-troncon")),
        "{names:?} — {:?}",
        generated.warnings
    );
    assert!(!names.iter().any(|name| name.contains("fill")), "{names:?}");
}

// --- Robustesse et invariant ---------------------------------------------

#[test]
fn degrade_trois_bandes_limite_a_deux_couleurs() {
    let mut image = blank(150, 50);
    rect(&mut image, 0, 0, 50, 50, [255, 0, 0, 255]);
    rect(&mut image, 50, 0, 100, 50, [0, 255, 0, 255]);
    rect(&mut image, 100, 0, 150, 50, [0, 0, 255, 255]);
    let mut settings = options();
    settings.max_colors = 2;
    let artwork = analyze(image, &settings);
    let colors: std::collections::HashSet<[u8; 3]> =
        artwork.components.iter().map(|c| c.color).collect();
    assert!(colors.len() <= 2, "couleurs={colors:?}");
}

#[test]
fn entrees_corrompues_et_dimensions_refusees_sans_panique() {
    let error = parse_bitmap(b"ceci n'est pas une image", &options()).unwrap_err();
    assert!(error.contains("Format"), "{error}");

    let mut image = blank(20, 20);
    rect(&mut image, 0, 0, 20, 20, [10, 20, 30, 255]);
    let valid = png(image);
    let error = parse_bitmap(&valid[..valid.len() / 2], &options()).unwrap_err();
    assert!(
        error.contains("illisible") || error.contains("corrompue"),
        "{error}"
    );

    assert!(
        validate_source_dimensions(8_001, 100)
            .unwrap_err()
            .contains("8000")
    );
    assert!(
        validate_source_dimensions(8_000, 8_000)
            .unwrap_err()
            .contains("40")
    );
    assert!(
        validate_source_dimensions(0, 10)
            .unwrap_err()
            .contains("vide")
    );
}

#[test]
fn invariant_repare_les_segments_run_et_refuse_le_satin_trop_large() {
    let mut run = vec![
        Stitch::new(0.0, 0.0, StitchType::Run, 0),
        Stitch::new(20.0, 0.0, StitchType::Run, 0),
    ];
    let repaired = enforce_stitch_invariant(&mut run, 6.0, 5.0).expect("réparable");
    assert!(repaired >= 3, "{repaired}");
    for pair in run.windows(2) {
        let gap = (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
        assert!(gap <= 6.5, "segment de {gap} mm");
    }

    let mut wide = Stitch::new(0.0, 0.0, StitchType::Satin, 0);
    wide.width = 12.0;
    wide.pull_compensation_mm = 0.4;
    let mut wide2 = wide.clone();
    wide2.x = 12.0;
    let error = enforce_stitch_invariant(&mut vec![wide, wide2], 6.0, 5.0).unwrap_err();
    assert!(error.contains("invariant"), "{error}");
    assert!(error.contains("satin"), "{error}");
}
