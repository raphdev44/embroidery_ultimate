//! Optimisation du parcours : fusions, séparateurs, réordonnancement.

use broderie_engine::demo::demo_motif;
use broderie_engine::model::{Motif, Stitch, StitchType};
use broderie_engine::optimize::optimize;

fn stitch(x: f64, y: f64, kind: StitchType) -> Stitch {
    Stitch::new(x, y, kind, 0)
}

fn motif(stitches: Vec<Stitch>) -> Motif {
    Motif::new("test", stitches)
}

#[test]
fn fusionne_les_points_colineaires() {
    let source = motif(vec![
        stitch(0.0, 0.0, StitchType::Run),
        stitch(0.5, 0.0, StitchType::Run),
        stitch(1.0, 0.0, StitchType::Run),
        stitch(1.0, 2.0, StitchType::Run),
    ]);
    let result = optimize(&source, 6.0);
    assert_eq!(result.report.merged_stitches, 1);
    assert_eq!(result.motif.stitches.len(), 3);
    assert!((result.motif.stitches[1].x - 1.0).abs() < 1e-9);
    assert!((result.motif.stitches[1].length - 1.0).abs() < 1e-9);
}

#[test]
fn ne_fusionne_pas_au_dela_du_point_maximal() {
    // Au-delà de 2 mm (seuil T5), la fusion créerait un saut non déclaré.
    let source = motif(vec![
        stitch(0.0, 0.0, StitchType::Run),
        stitch(1.5, 0.0, StitchType::Run),
        stitch(3.0, 0.0, StitchType::Run),
    ]);
    let result = optimize(&source, 6.0);
    assert_eq!(result.report.merged_stitches, 0);
    assert_eq!(result.motif.stitches.len(), 3);
}

#[test]
fn garde_les_angles() {
    let source = motif(vec![
        stitch(0.0, 0.0, StitchType::Run),
        stitch(3.0, 0.0, StitchType::Run),
        stitch(3.0, 3.0, StitchType::Run),
    ]);
    let result = optimize(&source, 6.0);
    assert_eq!(result.report.merged_stitches, 0);
    assert_eq!(result.motif.stitches.len(), 3);
}

#[test]
fn supprime_sauts_nuls_et_fusionne_les_sauts_consecutifs() {
    let source = motif(vec![
        stitch(0.0, 0.0, StitchType::Run),
        stitch(1.0, 0.0, StitchType::Run),
        stitch(1.0, 0.0, StitchType::Jump),
        stitch(5.0, 0.0, StitchType::Jump),
        stitch(5.0, 0.0, StitchType::Run),
        stitch(6.0, 0.0, StitchType::Run),
        stitch(6.0, 0.0, StitchType::Trim),
        stitch(6.0, 0.0, StitchType::Trim),
    ]);
    let result = optimize(&source, 6.0);
    let jumps: Vec<&Stitch> = result
        .motif
        .stitches
        .iter()
        .filter(|s| s.stitch_type == StitchType::Jump)
        .collect();
    assert_eq!(jumps.len(), 1, "un seul saut vers (5,0)");
    assert!((jumps[0].x - 5.0).abs() < 1e-9);
    assert!((jumps[0].jump - 4.0).abs() < 1e-9);
    // Le saut nul est supprimé, le suivant devient le seul saut du trajet.
    assert_eq!(result.report.removed_jumps, 1);
    assert_eq!(result.report.removed_trims, 2, "doublon + coupe finale");
}

#[test]
fn reordonne_les_objets_dune_meme_couleur() {
    let source = motif(vec![
        stitch(0.0, 0.0, StitchType::Run),
        stitch(1.0, 0.0, StitchType::Run),
        stitch(10.0, 0.0, StitchType::Jump),
        stitch(10.0, 0.0, StitchType::Run),
        stitch(11.0, 0.0, StitchType::Run),
        stitch(2.0, 0.0, StitchType::Jump),
        stitch(2.0, 0.0, StitchType::Run),
        stitch(3.0, 0.0, StitchType::Run),
    ]);
    let result = optimize(&source, 6.0);
    assert_eq!(result.report.reordered_objects, 1);
    assert!(
        (result.report.after.travel_mm - 8.0).abs() < 1e-9,
        "déplacements après : {}",
        result.report.after.travel_mm
    );
    assert!((result.report.before.travel_mm - 18.0).abs() < 1e-9);
    assert!(result.report.improved);
    assert!(
        result.report.after.travel_mm <= result.report.before.travel_mm + 1e-9,
        "l'optimisation ne doit jamais augmenter les déplacements ({} → {})",
        result.report.before.travel_mm,
        result.report.after.travel_mm
    );
    assert_eq!(result.motif.stitches.len(), source.stitches.len());
}

#[test]
fn ne_reordonne_pas_un_bloc_avec_coupe() {
    let source = motif(vec![
        stitch(0.0, 0.0, StitchType::Run),
        stitch(1.0, 0.0, StitchType::Run),
        stitch(1.0, 0.0, StitchType::Trim),
        stitch(10.0, 0.0, StitchType::Jump),
        stitch(10.0, 0.0, StitchType::Run),
        stitch(11.0, 0.0, StitchType::Run),
    ]);
    let result = optimize(&source, 6.0);
    assert_eq!(result.report.reordered_objects, 0);
    assert_eq!(
        result.report.after.travel_mm,
        result.report.before.travel_mm
    );
}

#[test]
fn fusionne_une_polyligne_dense() {
    let mut points = Vec::new();
    for index in 0..12 {
        points.push(stitch(index as f64 * 0.5, 0.0, StitchType::Run));
    }
    let source = motif(points);
    let result = optimize(&source, 6.0);
    assert!(
        result.report.after.points < result.report.before.points,
        "points avant {} / après {}",
        result.report.before.points,
        result.report.after.points
    );
    // Aucun point fusionné ne dépasse le seuil T5.
    for stitch in &result.motif.stitches {
        assert!(stitch.length <= 2.0 + 1e-9, "point de {} mm", stitch.length);
    }
    assert!(result.report.improved);
    assert!((result.motif.width_mm - source.width_mm).abs() < 1e-6);
}

#[test]
fn demo_est_deja_optimal() {
    let source = demo_motif();
    let result = optimize(&source, 6.0);
    assert_eq!(result.report.after.points, result.report.before.points);
    assert!(!result.report.improved);
    assert!((result.report.after.travel_mm - result.report.before.travel_mm).abs() < 1e-9);
    assert!((result.motif.width_mm - source.width_mm).abs() < 1e-6);
}

#[test]
fn motif_vide_reste_vide() {
    let result = optimize(&Motif::default(), 6.0);
    assert!(result.motif.stitches.is_empty());
    assert!(!result.report.improved);
}
