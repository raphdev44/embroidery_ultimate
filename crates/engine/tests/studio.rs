//! Tests du studio : lettrage vectoriel, composition d'éléments et édition.

use broderie_engine::demo::demo_motif;
use broderie_engine::document::{CompositeElement, ElementKind, Placement, compose};
use broderie_engine::edit::{EditOp, edit_motif};
use broderie_engine::font::{TextStyle, text_stitches};
use broderie_engine::metrics::compute_indicators;
use broderie_engine::presets::{COTON, PFAFF_750};
use broderie_engine::quality::evaluate;

fn moved(x: f64, y: f64) -> Placement {
    Placement {
        x,
        y,
        ..Placement::default()
    }
}

fn element(kind: ElementKind, color_index: u32, placement: Placement) -> CompositeElement {
    CompositeElement {
        kind,
        placement,
        color_index,
    }
}

fn text_kind(text: &str, height_mm: f64) -> ElementKind {
    ElementKind::Text {
        text: text.to_string(),
        height_mm,
        stroke_width_mm: 1.6,
        letter_spacing_mm: 0.4,
        style: "satin".to_string(),
    }
}

#[test]
fn lettrage_produit_des_points_centres_et_brodables() {
    let mut warnings = Vec::new();
    let style = TextStyle {
        height_mm: 14.0,
        stroke_width_mm: 2.0,
        letter_spacing_mm: 0.6,
        style: "satin".to_string(),
    };
    let stitches = text_stitches("BRODERIE", &style, 0, &mut warnings).expect("lettrage");

    assert!(stitches.len() > 200, "points = {}", stitches.len());
    assert!(
        stitches.iter().all(|s| s.length >= 0.49),
        "un point plus court que 0,5 mm serait refusé par T1"
    );
    assert!(
        stitches.iter().all(|s| s.length <= 12.1),
        "un point plus long que 12,1 mm serait refusé par T1"
    );

    let min_x = stitches.iter().map(|s| s.x).fold(f64::INFINITY, f64::min);
    let max_x = stitches
        .iter()
        .map(|s| s.x)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_y = stitches.iter().map(|s| s.y).fold(f64::INFINITY, f64::min);
    let max_y = stitches
        .iter()
        .map(|s| s.y)
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(((min_x + max_x) / 2.0).abs() < 1.0, "texte centré en X");
    assert!(((min_y + max_y) / 2.0).abs() < 1.0, "texte centré en Y");

    // Un texte seul ne doit déclencher ni largeur satin, ni compensation.
    let motif = broderie_engine::model::Motif::new("texte", stitches);
    let quality = evaluate(&motif, &PFAFF_750);
    let rule = |id: &str| quality.results.iter().find(|r| r.id == id).unwrap();
    assert!(rule("T2").ok, "{:?}", rule("T2").message);
    assert!(rule("T6").ok, "{:?}", rule("T6").message);
    assert!(rule("T1").ok, "{:?}", rule("T1").message);
}

#[test]
fn lettrage_run_reste_un_seul_trajet_sans_satin() {
    let mut warnings = Vec::new();
    let style = TextStyle {
        height_mm: 10.0,
        stroke_width_mm: 0.0,
        letter_spacing_mm: 0.2,
        style: "run".to_string(),
    };
    let stitches = text_stitches("AB", &style, 2, &mut warnings).expect("lettrage run");
    assert!(stitches.len() > 10);
    assert!(
        stitches
            .iter()
            .all(|s| s.stitch_type == broderie_engine::model::StitchType::Run),
        "le style run ne doit produire que des points de liaison"
    );
    assert!(stitches.iter().all(|s| s.color_index == 2));
}

#[test]
fn composition_cadre_et_lettrage_passe_les_controles_essentiels() {
    let elements = vec![
        element(
            ElementKind::Frame {
                width_mm: 40.0,
                height_mm: 24.0,
                thickness_mm: 2.0,
            },
            1,
            Placement::default(),
        ),
        element(text_kind("AB", 10.0), 0, Placement::default()),
    ];
    let composed = compose("Badge", &elements, &COTON).expect("composition");

    assert_eq!(composed.element_count, 2);
    assert!(composed.motif.stitches.len() > 100);
    assert!(composed.motif.width_mm > 35.0);
    assert!(composed.motif.height_mm > 20.0);

    let quality = evaluate(&composed.motif, &PFAFF_750);
    let rule = |id: &str| quality.results.iter().find(|r| r.id == id).unwrap();
    assert!(!quality.blocking, "cadre dépassé");
    assert!(rule("T1").ok, "T1 : {}", rule("T1").message);
    assert!(rule("T2").ok, "T2 : {}", rule("T2").message);
    assert!(rule("T6").ok, "T6 : {}", rule("T6").message);
    assert!(rule("T4").ok, "T4 : {}", rule("T4").message);
    assert!(rule("T5").ok, "T5 : {}", rule("T5").message);
}

#[test]
fn placement_applique_echelle_rotation_et_position() {
    let elements = vec![element(
        ElementKind::Line { length_mm: 10.0 },
        0,
        Placement {
            x: 20.0,
            y: -5.0,
            scale: 2.0,
            rotation_deg: 90.0,
            mirror_x: false,
            mirror_y: false,
        },
    )];
    let composed = compose("Ligne", &elements, &COTON).expect("composition");
    assert!((composed.motif.width_mm - 0.0).abs() < 1.0);
    assert!((composed.motif.height_mm - 20.0).abs() < 1.0);
    let center_x: f64 = composed.motif.stitches.iter().map(|s| s.x).sum::<f64>()
        / composed.motif.stitches.len() as f64;
    assert!((center_x - 20.0).abs() < 1.0, "centre X = {center_x}");
}

#[test]
fn composition_refuse_un_document_vide() {
    let error = compose("Vide", &[], &COTON).expect_err("doit refuser");
    assert!(error.contains("composition est vide"));
}

#[test]
fn composition_reprend_un_motif_deja_brode() {
    let source = demo_motif();
    let elements = vec![element(
        ElementKind::Motif {
            motif: source.clone(),
        },
        0,
        moved(10.0, 0.0),
    )];
    let composed = compose("Reprise", &elements, &COTON).expect("composition");
    assert_eq!(composed.element_count, 1);
    assert_eq!(composed.motif.stitches.len(), source.stitches.len());
    assert!((composed.motif.width_mm - source.width_mm).abs() < 1e-6);
    assert!((composed.motif.area_mm2 - source.area_mm2).abs() < 1e-6);
}

#[test]
fn edition_rotation_et_translation_conservent_la_geometrie() {
    let motif = demo_motif();
    let (rotated, changed) = edit_motif(&motif, &EditOp::Rotate { deg: 90.0 }).expect("rotation");
    assert_eq!(changed, motif.stitches.len());
    assert!((rotated.width_mm - motif.height_mm).abs() < 1e-6);
    assert!((rotated.height_mm - motif.width_mm).abs() < 1e-6);
    assert_eq!(rotated.stitches.len(), motif.stitches.len());

    let (moved_motif, _) =
        edit_motif(&motif, &EditOp::Translate { dx: 12.0, dy: -4.0 }).expect("translation");
    assert!((moved_motif.width_mm - motif.width_mm).abs() < 1e-6);
    assert!((moved_motif.height_mm - motif.height_mm).abs() < 1e-6);
}

#[test]
fn edition_miroir_et_echelle_restent_coherentes() {
    let motif = demo_motif();
    let (mirrored, _) = edit_motif(&motif, &EditOp::Mirror { axis: "x".into() }).expect("miroir");
    let old_center = (motif
        .stitches
        .iter()
        .map(|s| s.x)
        .fold(f64::INFINITY, f64::min)
        + motif
            .stitches
            .iter()
            .map(|s| s.x)
            .fold(f64::NEG_INFINITY, f64::max))
        / 2.0;
    let new_center = (mirrored
        .stitches
        .iter()
        .map(|s| s.x)
        .fold(f64::INFINITY, f64::min)
        + mirrored
            .stitches
            .iter()
            .map(|s| s.x)
            .fold(f64::NEG_INFINITY, f64::max))
        / 2.0;
    assert!((old_center - new_center).abs() < 1e-6);

    let (scaled, _) = edit_motif(&motif, &EditOp::Scale { factor: 2.0 }).expect("échelle");
    assert!((scaled.width_mm - motif.width_mm * 2.0).abs() < 1e-6);
    assert!((scaled.height_mm - motif.height_mm * 2.0).abs() < 1e-6);
    assert!((scaled.area_mm2 / motif.area_mm2 - 4.0).abs() < 1e-6);
    let satin = scaled
        .stitches
        .iter()
        .find(|s| s.stitch_type == broderie_engine::model::StitchType::Satin)
        .expect("point satin");
    assert!(satin.width > 0.0);
}

#[test]
fn suppression_de_couleur_renumerote_et_recalcule_la_surface() {
    let motif = demo_motif();
    let colors_before = compute_indicators(&motif).color_count;
    assert!(colors_before >= 2);
    let (edited, removed) =
        edit_motif(&motif, &EditOp::DeleteColor { color_index: 1 }).expect("suppression");
    assert!(removed > 0);
    assert!(edited.stitches.iter().all(|s| s.color_index != 1));
    assert_eq!(compute_indicators(&edited).color_count, colors_before - 1);
    assert_eq!(
        edited.stitches.len(),
        motif.stitches.len() - removed,
        "seuls les points de la couleur visée sont retirés"
    );
}

#[test]
fn edition_refuse_une_echelle_invalide() {
    let motif = demo_motif();
    assert!(edit_motif(&motif, &EditOp::Scale { factor: 0.0 }).is_err());
    assert!(edit_motif(&motif, &EditOp::Mirror { axis: "z".into() }).is_err());
    assert!(edit_motif(&motif, &EditOp::DeleteColor { color_index: 99 }).is_err());
}
