//! Tests de la digitalisation bitmap v2 (segmentation, fond, classification,
//! satin sur rails, run axial, fill à trous et robustesse).

use std::io::Cursor;

use broderie_engine::assign_bitmap::assign_bitmap;
use broderie_engine::bitmap::{
    BitmapArtwork, BitmapOptions, DigitizeMode, parse_bitmap, validate_source_dimensions,
};
use broderie_engine::model::{Point, StitchType};
use broderie_engine::presets::COTON;
use image::{ImageFormat, Rgba, RgbaImage};

fn blank(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, 0]))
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
        // Ces tests vérifient le mode zones ; le mode automatique est couvert
        // par `bitmap_v3.rs`.
        digitize_mode: DigitizeMode::Zones,
        ..BitmapOptions::default()
    }
}

fn analyze(image: RgbaImage, options: &BitmapOptions) -> BitmapArtwork {
    parse_bitmap(&png(image), options).expect("image valide")
}

struct Generated {
    objects: Vec<broderie_engine::model::StitchObject>,
    assignment: Vec<broderie_engine::assign::Assignment>,
    area_mm2: f64,
}

fn generate(artwork: &BitmapArtwork, satin_limit: f64) -> Generated {
    let mut warnings = artwork.warnings.clone();
    let generated = assign_bitmap(artwork, &COTON, &mut warnings, satin_limit);
    Generated {
        objects: generated.objects,
        assignment: generated.assignment,
        area_mm2: generated.area_mm2,
    }
}

fn points_of(
    generated: &Generated,
    filter: impl Fn(&broderie_engine::model::Stitch) -> bool,
) -> Vec<Point> {
    generated
        .objects
        .iter()
        .flat_map(|object| object.stitches.iter())
        .filter(|stitch| filter(stitch))
        .map(|stitch| (stitch.x, stitch.y))
        .collect()
}

fn fill_points(generated: &Generated) -> Vec<Point> {
    points_of(generated, |stitch| {
        stitch.stitch_type == StitchType::Fill && !broderie_engine::model::is_underlay_fill(stitch)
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
    let mut cxx = 0.0;
    let mut cyy = 0.0;
    let mut cxy = 0.0;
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

#[test]
fn deux_rectangles_donnent_deux_remplissages() {
    let mut image = blank(200, 100);
    rect(&mut image, 20, 10, 80, 90, [220, 40, 60, 255]);
    rect(&mut image, 120, 30, 180, 70, [30, 80, 180, 255]);

    let artwork = analyze(image, &options());
    assert_eq!(artwork.components.len(), 2, "{:?}", artwork.warnings);
    assert_eq!(artwork.shapes.len(), 2);
    assert!(artwork.shapes.iter().all(|shape| shape.all_closed()));

    let mut areas: Vec<f64> = artwork.components.iter().map(|c| c.area_mm2).collect();
    areas.sort_by(|a, b| b.partial_cmp(a).unwrap());
    assert!((areas[0] - 1200.0).abs() / 1200.0 < 0.20, "{areas:?}");
    assert!((areas[1] - 600.0).abs() / 600.0 < 0.20, "{areas:?}");

    let generated = generate(&artwork, 5.0);
    assert_eq!(generated.assignment.len(), 2);
    assert!(generated.assignment.iter().all(|a| a.stitch_type == "fill"));
    for object in &generated.objects {
        assert!(!object.stitches.is_empty());
    }
    assert!(
        (generated.area_mm2 - 1800.0).abs() / 1800.0 < 0.20,
        "{}",
        generated.area_mm2
    );
    let fills = fill_points(&generated);
    assert!(!fills.is_empty());
    for (x, y) in &fills {
        assert!(*x >= 0.0 && *x <= 100.1, "x={x}");
        assert!(*y >= 0.0 && *y <= 50.1, "y={y}");
    }
}

#[test]
fn contour_lisse_suit_le_cercle_sans_escalier() {
    // Cercle de 120 px dans une image de 140 px : à 100 mm de large, le pixel
    // vaut 0,71 mm et l'escalier ne peut pas être effacé par la seule
    // simplification. Le contour doit rester sur le cercle, sans cran à 90°.
    let mut image = blank(140, 140);
    for y in 0..140u32 {
        for x in 0..140u32 {
            let dx = x as f64 + 0.5 - 70.0;
            let dy = y as f64 + 0.5 - 70.0;
            if dx.hypot(dy) <= 60.0 {
                image.put_pixel(x, y, Rgba([210, 60, 90, 255]));
            }
        }
    }

    let artwork = analyze(image, &options());
    assert_eq!(artwork.components.len(), 1, "{:?}", artwork.warnings);
    let component = &artwork.components[0];
    assert!(
        component.outer.len() >= 24,
        "{} sommets",
        component.outer.len()
    );

    let scale = 100.0 / 140.0;
    let center = 70.0 * scale;
    let radius = 60.0 * scale;
    for point in &component.outer {
        let measured = ((point.0 - center).powi(2) + (point.1 - center).powi(2)).sqrt();
        assert!(
            (measured - radius).abs() < 1.2,
            "sommet hors du cercle : r={measured} pour {radius}"
        );
    }

    let n = component.outer.len();
    let mut spikes = 0usize;
    for index in 0..n {
        let prev = component.outer[(index + n - 1) % n];
        let current = component.outer[index];
        let next = component.outer[(index + 1) % n];
        let (ax, ay) = (current.0 - prev.0, current.1 - prev.1);
        let (bx, by) = (next.0 - current.0, next.1 - current.1);
        let (na, nb) = (ax.hypot(ay), bx.hypot(by));
        if na < 1e-9 || nb < 1e-9 {
            continue;
        }
        let turn = ((ax * bx + ay * by) / (na * nb))
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees();
        if turn >= 60.0 {
            spikes += 1;
        }
    }
    assert_eq!(spikes, 0, "crans d'escalier conservés : {spikes}");
}

#[test]
fn aplat_de_couleur_repose_sur_une_base_tatami() {
    // Zone de couleur pleine : elle doit être piquée sur une base tatami à 90°
    // (pas seulement un edge run), avant la couverture fine.
    let mut image = blank(200, 200);
    rect(&mut image, 20, 20, 180, 180, [40, 140, 90, 255]);

    let artwork = analyze(image, &options());
    let generated = generate(&artwork, 5.0);
    assert_eq!(generated.assignment.len(), 1);
    assert_eq!(generated.assignment[0].stitch_type, "fill");

    let stitches: Vec<&broderie_engine::model::Stitch> = generated
        .objects
        .iter()
        .flat_map(|object| object.stitches.iter())
        .collect();
    let base: Vec<&broderie_engine::model::Stitch> = stitches
        .iter()
        .copied()
        .filter(|stitch| broderie_engine::model::is_underlay_fill(stitch))
        .collect();
    assert!(base.len() > 100, "base tatami = {}", base.len());
    for stitch in &base {
        assert!(
            (stitch.spacing - 2.0).abs() < 1e-9,
            "espacement de base {}",
            stitch.spacing
        );
    }

    let first_cover = stitches
        .iter()
        .position(|stitch| {
            stitch.stitch_type == StitchType::Fill
                && !broderie_engine::model::is_underlay_fill(stitch)
        })
        .expect("couverture");
    let last_base = stitches
        .iter()
        .rposition(|stitch| broderie_engine::model::is_underlay_fill(stitch))
        .expect("base tatami");
    assert!(
        last_base < first_cover,
        "la base doit précéder la couverture"
    );

    assert!(
        stitches
            .iter()
            .any(|stitch| stitch.stitch_type == StitchType::Run && stitch.underlayer),
        "edge run conservé en plus de la base"
    );
    for stitch in &base {
        assert!(
            (9.99..=90.01).contains(&stitch.x) && (9.99..=90.01).contains(&stitch.y),
            "point de base hors de l'aplat : ({}, {})",
            stitch.x,
            stitch.y
        );
    }
}

#[test]
fn anneau_trou_soustrait_et_satin_sur_le_contour() {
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
    assert_eq!(artwork.components.len(), 1, "{:?}", artwork.warnings);
    let ring = &artwork.components[0];
    assert!(!ring.holes.is_empty(), "le trou doit être soustrait");
    assert!(
        (ring.thickness_mm - 4.17).abs() < 1.0,
        "épaisseur {}",
        ring.thickness_mm
    );

    let generated = generate(&artwork, 5.0);
    assert_eq!(generated.assignment.len(), 1);
    assert_eq!(generated.assignment[0].stitch_type, "satin");

    let scale = 100.0 / 120.0;
    let center = 60.0 * scale;
    let inner_mm = 45.0 * scale;
    let outer_mm = 51.0 * scale;
    let fills = fill_points(&generated);
    for (x, y) in &fills {
        let radius = ((x - center).powi(2) + (y - center).powi(2)).sqrt();
        assert!(radius > inner_mm, "point de fill dans le trou : r={radius}");
    }

    let satins = satin_points(&generated);
    assert!(satins.len() > 100, "points satin = {}", satins.len());
    for (x, y) in &satins {
        let radius = ((x - center).powi(2) + (y - center).powi(2)).sqrt();
        // Dans le contour extérieur dilaté (compensation ≤ 0,4 mm) et hors du trou.
        assert!(
            radius <= outer_mm + 1.0 && radius >= inner_mm - 1.0,
            "point satin hors de l'anneau : r={radius}"
        );
        // Aucun segment ne coupe les coins vides de la boîte englobante.
        assert!(radius <= 43.0, "coin vide atteint : r={radius}");
    }
}

#[test]
fn petale_diagonal_en_satin_oriente_sur_l_axe() {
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
    assert_eq!(artwork.components.len(), 1, "{:?}", artwork.warnings);
    let petal = &artwork.components[0];
    assert!(
        (petal.thickness_mm - 2.0).abs() < 0.6,
        "{}",
        petal.thickness_mm
    );
    assert!(petal.elongation > 5.0, "{}", petal.elongation);

    let generated = generate(&artwork, 5.0);
    assert_eq!(generated.assignment[0].stitch_type, "satin");
    let satins = satin_points(&generated);
    assert!(!satins.is_empty());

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
    let angle = pca_angle(&satins);
    assert!(
        angle_difference(angle, 30.0) < 10.0,
        "angle satin {angle} au lieu de 30"
    );
}

#[test]
fn fill_diagonal_suit_l_angle_principal() {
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
    assert_eq!(artwork.components.len(), 1, "{:?}", artwork.warnings);
    let shape = &artwork.components[0];
    assert!(
        (shape.thickness_mm - 7.5).abs() < 1.0,
        "{}",
        shape.thickness_mm
    );
    assert!(
        angle_difference(shape.angle_deg, 30.0) < 10.0,
        "angle mesuré {}",
        shape.angle_deg
    );

    let generated = generate(&artwork, 5.0);
    assert_eq!(generated.assignment[0].stitch_type, "fill");
    let fills = fill_points(&generated);
    assert!(fills.len() > 50, "points de fill = {}", fills.len());
    let angle = pca_angle(&fills);
    assert!(
        angle_difference(angle, 30.0) < 10.0,
        "angle de fill {angle} au lieu de 30"
    );
}

#[test]
fn trait_fin_courbe_pique_sur_l_axe_median() {
    let mut image = blank(600, 600);
    let (cx, cy) = (300.0, 300.0);
    for y in 0..600 {
        for x in 0..600 {
            let dx = x as f64 + 0.5 - cx;
            let dy = y as f64 + 0.5 - cy;
            let radius = dx.hypot(dy);
            let angle = dy.atan2(dx);
            if (240.0..=244.0).contains(&radius) && angle.abs() <= 1.6 {
                image.put_pixel(x, y, Rgba([30, 60, 200, 255]));
            }
        }
    }

    let artwork = analyze(image, &options());
    assert_eq!(artwork.components.len(), 1, "{:?}", artwork.warnings);
    let trait_component = &artwork.components[0];
    assert!(
        trait_component.thickness_mm <= 0.9,
        "{}",
        trait_component.thickness_mm
    );
    assert!(!trait_component.skeleton.is_empty(), "squelette attendu");

    let generated = generate(&artwork, 5.0);
    assert_eq!(generated.assignment[0].stitch_type, "run");
    let runs = run_points(&generated);
    assert!(runs.len() > 20, "points de run = {}", runs.len());

    let scale = 100.0 / 600.0;
    for (x, y) in &runs {
        let radius = ((x - 300.0 * scale).powi(2) + (y - 300.0 * scale).powi(2)).sqrt();
        // Axe médian : au moins 0,8 px à l'intérieur de chaque bord du trait.
        assert!(
            radius >= 240.2 * scale && radius <= 243.8 * scale,
            "point de run sur le périmètre : r={radius}"
        );
    }
    // Espacement ≤ 2 mm à l'intérieur de chaque séquence de run continue
    // (les fragments sont reliés par des sauts déclarés, pas par des traits).
    let mut checked = 0usize;
    for object in &generated.objects {
        let mut previous: Option<(f64, f64)> = None;
        for stitch in &object.stitches {
            if stitch.stitch_type != StitchType::Run {
                previous = None;
                continue;
            }
            if let Some((x, y)) = previous {
                let gap = (stitch.x - x).hypot(stitch.y - y);
                assert!(gap <= 2.01, "espacement de run {gap}");
                checked += 1;
            }
            previous = Some((stitch.x, stitch.y));
        }
    }
    assert!(checked > 20, "séquences de run vérifiées = {checked}");
}

#[test]
fn fond_automatique_retire_le_fond_des_bords() {
    let mut image = blank(200, 200);
    rect(&mut image, 0, 0, 200, 200, [51, 102, 153, 255]);
    rect(&mut image, 70, 70, 130, 130, [220, 40, 60, 255]);

    let artwork = analyze(image, &options());
    assert_eq!(artwork.components.len(), 1, "{:?}", artwork.warnings);
    let component = &artwork.components[0];
    assert!(component.color[0] > 150, "couleur {:?}", component.color);
    assert!(
        (component.area_mm2 - 900.0).abs() / 900.0 < 0.20,
        "{}",
        component.area_mm2
    );
}

#[test]
fn fond_interieur_retire_par_couleur_explicite_et_portee_all() {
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
    settings.background_mode = broderie_engine::bitmap::BackgroundMode::Color;
    settings.background_color = Some([221, 170, 204]);
    settings.background_scope = Some(broderie_engine::bitmap::BackgroundScope::All);
    settings.background_tolerance = 24.0;

    let artwork = analyze(image, &settings);
    assert_eq!(artwork.components.len(), 1, "{:?}", artwork.warnings);
    let ring = &artwork.components[0];
    assert!(ring.color[2] > ring.color[0], "couleur {:?}", ring.color);
    assert!(
        !ring.holes.is_empty(),
        "le fond intérieur doit être un trou"
    );
    assert!(
        artwork
            .warnings
            .iter()
            .all(|warning| !warning.contains("n'a retiré aucune zone")),
        "{:?}",
        artwork.warnings
    );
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

    let error = validate_source_dimensions(8_001, 100).unwrap_err();
    assert!(error.contains("8000"), "{error}");
    let error = validate_source_dimensions(8_000, 8_000).unwrap_err();
    assert!(error.contains("40"), "{error}");
    let error = validate_source_dimensions(0, 10).unwrap_err();
    assert!(error.contains("vide"), "{error}");
}

#[test]
fn teinte_minoritaire_distincte_conservee_dans_la_palette() {
    // Grand aplat marine + petit disque jaune : la quantification doit garder
    // une couleur propre au jaune, même minoritaire, au lieu de la fondre dans
    // le marine ou de la répartir en fragments.
    let mut image = blank(600, 300);
    // Marge transparente : le marine ne touche pas les bords (sinon le mode
    // auto_borders le prendrait pour le fond).
    rect(&mut image, 8, 40, 492, 260, [20, 45, 100, 255]);
    let (cx, cy, radius) = (545.0f64, 150.0f64, 42.0f64);
    for y in 0..300u32 {
        for x in 0..600u32 {
            let dx = x as f64 + 0.5 - cx;
            let dy = y as f64 + 0.5 - cy;
            if dx * dx + dy * dy <= radius * radius {
                image.put_pixel(x, y, Rgba([242, 183, 30, 255]));
            }
        }
    }
    let options = BitmapOptions {
        max_colors: 8,
        target_width_mm: 120.0,
        ..BitmapOptions::default()
    };
    let artwork = analyze(image, &options);
    let yellow = artwork.components.iter().find(|component| {
        component.color[0] > 200 && component.color[1] > 130 && component.color[2] < 100
    });
    let yellow = yellow.expect("le jaune minoritaire garde une couleur propre");
    assert!(
        yellow.area_mm2 > 5.0,
        "aire jaune trop faible : {:.2} mm²",
        yellow.area_mm2
    );
    assert!(
        artwork
            .components
            .iter()
            .any(|component| component.color[2] > 70 && component.color[0] < 80),
        "le marine doit rester présent"
    );
}
