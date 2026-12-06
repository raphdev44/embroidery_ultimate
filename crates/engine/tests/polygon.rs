//! Nouveaux comportements : fill polygonal, run, affectation SVG.

use broderie_engine::assign::assign_artwork;
use broderie_engine::fill::UnderlayMode;
use broderie_engine::geometry::point_in_polygon;
use broderie_engine::model::StitchType;
use broderie_engine::polygon::fill_polygon;
use broderie_engine::presets::{COTON, JERSEY};
use broderie_engine::run::generate_run;
use broderie_engine::svg::parse_svg;

/// Distance d'un point au segment [a, b].
fn point_segment_distance(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let norm2 = dx * dx + dy * dy;
    if norm2 <= 1e-18 {
        return (p.0 - a.0).hypot(p.1 - a.1);
    }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / norm2).clamp(0.0, 1.0);
    let (x, y) = (a.0 + t * dx, a.1 + t * dy);
    (p.0 - x).hypot(p.1 - y)
}

/// Un point du remplissage doit être dans le polygone, bords compris.
fn inside_or_on_boundary(p: (f64, f64), polygon: &[(f64, f64)]) -> bool {
    if point_in_polygon(p, polygon) {
        return true;
    }
    (0..polygon.len()).any(|i| {
        let a = polygon[i];
        let b = polygon[(i + 1) % polygon.len()];
        point_segment_distance(p, a, b) < 1e-6
    })
}

const L_SHAPE: [(f64, f64); 6] = [
    (0.0, 0.0),
    (40.0, 0.0),
    (40.0, 10.0),
    (10.0, 10.0),
    (10.0, 30.0),
    (0.0, 30.0),
];

#[test]
fn fill_polygonal_dans_le_polygone_et_compte_coherent() {
    let stitches = fill_polygon(&L_SHAPE, 0.0, 0.40, 3.0, 0, UnderlayMode::None).expect("fill");
    assert!(!stitches.is_empty());
    for s in &stitches {
        assert!(
            inside_or_on_boundary((s.x, s.y), &L_SHAPE),
            "point hors polygone : ({}, {})",
            s.x,
            s.y
        );
    }
    // Aire = 40×10 + 10×20 = 600 mm² ; 600 / (3 × 0,4) = 500 points attendus.
    let expected = 600.0 / (3.0 * 0.40);
    let deviation = (stitches.len() as f64 - expected).abs() / expected;
    assert!(deviation <= 0.15, "compte {} vs {expected}", stitches.len());
}

#[test]
fn fill_polygonal_angle_30_reste_dans_le_polygone() {
    let square = [(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (0.0, 40.0)];
    let stitches = fill_polygon(&square, 30.0, 0.40, 3.0, 0, UnderlayMode::None).expect("fill");
    assert!(!stitches.is_empty());
    for s in &stitches {
        assert!(inside_or_on_boundary((s.x, s.y), &square), "hors polygone");
    }
    let expected = 1600.0 / (3.0 * 0.40);
    let deviation = (stitches.len() as f64 - expected).abs() / expected;
    assert!(deviation <= 0.15, "compte {} vs {expected}", stitches.len());
}

#[test]
fn fill_polygonal_avec_sous_couche() {
    let stitches = fill_polygon(&L_SHAPE, 0.0, 0.40, 3.0, 0, UnderlayMode::Edge).expect("fill");
    let runs = stitches
        .iter()
        .filter(|s| s.stitch_type == StitchType::Run)
        .count();
    assert!(runs > 0, "une sous-couche edge run est attendue");
    assert!(
        stitches
            .iter()
            .filter(|s| s.stitch_type == StitchType::Fill)
            .all(|s| s.underlayer)
    );
}

#[test]
fn run_espacements_et_bornes() {
    let polyline = [(0.0, 0.0), (11.0, 0.0), (11.0, 7.0)];
    let stitches = generate_run(&polyline, 2.0, 0).expect("run");
    assert!(stitches.len() >= 2);
    assert!((stitches[0].x - 0.0).abs() < 1e-12);
    assert!((stitches[0].y - 0.0).abs() < 1e-12);
    let last = stitches.last().unwrap();
    assert!((last.x - 11.0).abs() < 1e-9);
    assert!((last.y - 7.0).abs() < 1e-9);
    for w in stitches.windows(2) {
        let d = (w[1].x - w[0].x).hypot(w[1].y - w[0].y);
        assert!(d <= 2.0 + 1e-9, "espacement {d}");
    }
}

#[test]
fn affectation_rectangle_40x20_en_fill() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg"><rect x="0" y="0" width="40" height="20" fill="#ff0000"/></svg>"##;
    let artwork = parse_svg(svg).expect("svg");
    let mut warnings = Vec::new();
    let generated = assign_artwork(&artwork.shapes, &COTON, &mut warnings);
    assert_eq!(generated.assignment.len(), 1);
    assert_eq!(generated.assignment[0].stitch_type, "fill");
    assert_eq!(generated.assignment[0].color_index, 0);
    assert!(
        generated.objects[0]
            .stitches
            .iter()
            .any(|s| s.stitch_type == StitchType::Fill)
    );
    assert!(
        generated.objects[0]
            .stitches
            .iter()
            .any(|s| s.stitch_type == StitchType::Run && s.underlayer)
    );
}

#[test]
fn affectation_bande_40x3_en_satin() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg"><rect x="0" y="0" width="40" height="3" fill="#00ff00"/></svg>"##;
    let artwork = parse_svg(svg).expect("svg");
    let mut warnings = Vec::new();
    let generated = assign_artwork(&artwork.shapes, &COTON, &mut warnings);
    assert_eq!(generated.assignment[0].stitch_type, "satin");
    assert!(
        generated.objects[0]
            .stitches
            .iter()
            .all(|s| s.stitch_type == StitchType::Satin)
    );
}

#[test]
fn affectation_ligne_ouverte_en_run() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg"><path d="M0 0 L40 0" stroke="#0000ff" fill="none"/></svg>"##;
    let artwork = parse_svg(svg).expect("svg");
    let mut warnings = Vec::new();
    let generated = assign_artwork(&artwork.shapes, &COTON, &mut warnings);
    assert_eq!(generated.assignment[0].stitch_type, "run");
}

#[test]
fn deux_couleurs_sont_indexees_dans_l_ordre_d_apparition() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg">
        <rect x="0" y="0" width="40" height="20" fill="#ff0000"/>
        <path d="M0 30 L40 30" stroke="#0000ff" fill="none"/>
    </svg>"##;
    let artwork = parse_svg(svg).expect("svg");
    let mut warnings = Vec::new();
    let generated = assign_artwork(&artwork.shapes, &COTON, &mut warnings);
    assert_eq!(generated.assignment.len(), 2);
    assert_eq!(generated.assignment[0].color_index, 0);
    assert_eq!(generated.assignment[1].color_index, 1);
}

#[test]
fn element_non_pris_en_charge_averti_sans_panic() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg">
        <text x="0" y="10">Bonjour</text>
        <rect x="0" y="0" width="40" height="20" fill="#ff0000"/>
    </svg>"##;
    let artwork = parse_svg(svg).expect("svg");
    assert_eq!(artwork.shapes.len(), 1);
    assert!(
        artwork
            .warnings
            .iter()
            .any(|w| w.contains("<text>") && w.contains("ignoré"))
    );
}

#[test]
fn courbes_et_arcs_sont_aplatis() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg">
        <path d="M0 0 C10 0 10 10 20 10 A5 5 0 0 1 30 10" stroke="#000000" fill="none"/>
    </svg>"##;
    let artwork = parse_svg(svg).expect("svg");
    let subpath = &artwork.shapes[0].subpaths[0];
    assert!(subpath.points.len() > 10, "courbes aplaties");
    let last = subpath.points.last().unwrap();
    assert!((last.0 - 30.0).abs() < 1e-6);
    assert!((last.1 - 10.0).abs() < 1e-6);
}

#[test]
fn svg_invalide_renvoie_une_erreur_francaise() {
    let err = parse_svg("<svg><path d=").expect_err("doit échouer");
    assert!(err.contains("SVG illisible"), "{err}");
}

#[test]
fn le_tissu_jersey_change_la_densite_du_fill() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg"><rect x="0" y="0" width="40" height="20" fill="#123456"/></svg>"##;
    let artwork = parse_svg(svg).expect("svg");
    let mut warnings = Vec::new();
    let coton = assign_artwork(&artwork.shapes, &COTON, &mut warnings);
    let jersey = assign_artwork(&artwork.shapes, &JERSEY, &mut warnings);
    let cover = |object: &broderie_engine::model::StitchObject| {
        object
            .stitches
            .iter()
            .find(|s| {
                s.stitch_type == StitchType::Fill && !broderie_engine::model::is_underlay_fill(s)
            })
            .unwrap()
            .spacing
    };
    let coton_spacing = cover(&coton.objects[0]);
    let jersey_spacing = cover(&jersey.objects[0]);
    assert!((coton_spacing - 0.40).abs() < 1e-12);
    assert!((jersey_spacing - 0.35).abs() < 1e-12);
    assert!(jersey.objects[0].stitches.iter().any(|s| s.underlayer));
}
