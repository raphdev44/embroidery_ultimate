//! Parité chiffrée avec l'oracle Python (`sources/engine/`).

use broderie_engine::compensation::pull_compensation_for_width;
use broderie_engine::compose::assemble;
use broderie_engine::demo::demo_motif;
use broderie_engine::fill::{UnderlayMode, generate_fill};
use broderie_engine::model::{Motif, Stitch, StitchObject, StitchType, is_underlay_fill};
use broderie_engine::satin::generate_satin;
use broderie_engine::sequencing::{order_objects, route_cost, sequence_objects};

fn count_type(motif: &Motif, kind: StitchType) -> usize {
    motif
        .stitches
        .iter()
        .filter(|s| s.stitch_type == kind)
        .count()
}

fn obj(x: f64, y: f64, color: u32) -> StitchObject {
    StitchObject::new(
        vec![Stitch::new(x, y, StitchType::Run, color)],
        color,
        "point",
    )
}

#[test]
fn compensation_sans_interpolation() {
    assert_eq!(pull_compensation_for_width(1.5), 0.15);
    assert_eq!(pull_compensation_for_width(2.0), 0.15);
    assert_eq!(pull_compensation_for_width(2.001), 0.275);
    assert_eq!(pull_compensation_for_width(6.0), 0.275);
    assert_eq!(pull_compensation_for_width(6.001), 0.40);
    assert_eq!(pull_compensation_for_width(8.0), 0.40);
}

#[test]
fn satin_10mm_donne_52_points_et_3275mm() {
    let stitches = generate_satin(
        &[(0.0, 0.0), (10.0, 0.0)],
        &[(0.0, 3.0), (10.0, 3.0)],
        Some(3.0),
        0.40,
        0,
    )
    .expect("satin");

    assert_eq!(stitches.len(), 52);
    assert!((stitches[0].length - 3.275).abs() < 1e-9);
    assert!((stitches[0].pull_compensation_mm - 0.275).abs() < 1e-12);
    // Les rails sont écartés de la compensation (moitié de chaque côté).
    assert!((stitches[0].y + 0.1375).abs() < 1e-9);
    assert!(stitches.iter().all(|s| s.stitch_type == StitchType::Satin));
    assert!(stitches.iter().all(|s| (s.width - 3.0).abs() < 1e-12));
}

#[test]
fn satin_30mm_donne_152_points() {
    let stitches = generate_satin(
        &[(0.0, 0.0), (30.0, 0.0)],
        &[(0.0, 3.0), (30.0, 3.0)],
        Some(3.0),
        0.40,
        0,
    )
    .expect("satin");
    assert_eq!(stitches.len(), 152);
}

#[test]
fn fill_50x40_sans_sous_couche_donne_1717_points() {
    let stitches = generate_fill(50.0, 40.0, 0.0, 3.0, 0.40, 0, UnderlayMode::None).expect("fill");
    assert_eq!(stitches.len(), 1717);
    assert!(stitches.iter().all(|s| s.stitch_type == StitchType::Fill));
}

#[test]
fn fill_20x20_edge_donne_398_points_dont_40_run() {
    let stitches = generate_fill(20.0, 20.0, 0.0, 3.0, 0.40, 0, UnderlayMode::Edge).expect("fill");
    assert_eq!(stitches.len(), 398);
    let runs = stitches
        .iter()
        .filter(|s| s.stitch_type == StitchType::Run)
        .count();
    assert_eq!(runs, 40);
    let jumps = stitches
        .iter()
        .filter(|s| s.stitch_type == StitchType::Jump)
        .count();
    assert_eq!(jumps, 1);
}

#[test]
fn fill_4x4_sans_sous_couche_donne_17_points() {
    let stitches = generate_fill(4.0, 4.0, 0.0, 3.0, 0.40, 0, UnderlayMode::Edge).expect("fill");
    assert_eq!(stitches.len(), 17);
    assert!(stitches.iter().all(|s| !s.underlayer));
}

#[test]
fn fill_50x40_tatami_donne_2078_points_dont_357_tatami() {
    let stitches = generate_fill(50.0, 40.0, 0.0, 3.0, 0.40, 0, UnderlayMode::Fill).expect("fill");
    assert_eq!(stitches.len(), 2078);
    let tatami = stitches.iter().filter(|s| is_underlay_fill(s)).count();
    assert_eq!(tatami, 357);
}

#[test]
fn sequencing_carre_ordre_0_1_3_2_et_cout_30() {
    let objects = [
        obj(0.0, 0.0, 0),
        obj(10.0, 0.0, 0),
        obj(0.0, 10.0, 0),
        obj(10.0, 10.0, 0),
    ];
    let before = route_cost(&objects);
    assert!((before - 34.14213562373095).abs() < 1e-9);

    let ordered = order_objects(&objects, true);
    let positions: Vec<(f64, f64)> = ordered
        .iter()
        .map(|o| {
            let s = &o.stitches[0];
            (s.x, s.y)
        })
        .collect();
    assert_eq!(
        positions,
        vec![(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]
    );
    assert!((route_cost(&ordered) - 30.0).abs() < 1e-9);
}

#[test]
fn seuils_de_saut_1999_2000_2001() {
    for (gap, expected_jumps) in [(1.999, 0usize), (2.000, 0), (2.001, 1)] {
        let objects = [obj(0.0, 0.0, 0), obj(gap, 0.0, 0)];
        let sequence = sequence_objects(&objects, 2.0, true);
        let jumps = sequence
            .iter()
            .filter(|s| s.stitch_type == StitchType::Jump)
            .count();
        assert_eq!(jumps, expected_jumps, "écart de {gap} mm");
    }
}

#[test]
fn regroupement_par_couleur_0_1_0_donne_0_0_1() {
    let objects = [obj(0.0, 0.0, 0), obj(0.0, 10.0, 1), obj(10.0, 0.0, 0)];
    let ordered = order_objects(&objects, true);
    let colors: Vec<u32> = ordered.iter().map(|o| o.color_index).collect();
    assert_eq!(colors, vec![0, 0, 1]);
}

#[test]
fn demo_739_points_152_satin_536_fill_50_sous_couche_1_jump() {
    let motif = demo_motif();
    assert_eq!(motif.stitches.len(), 739);
    assert_eq!(count_type(&motif, StitchType::Satin), 152);
    assert_eq!(count_type(&motif, StitchType::Fill), 536);
    assert_eq!(count_type(&motif, StitchType::Run), 50);
    assert_eq!(count_type(&motif, StitchType::Jump), 1);
    let underlay = motif
        .stitches
        .iter()
        .filter(|s| s.underlayer && s.stitch_type == StitchType::Run)
        .count();
    assert_eq!(underlay, 50);
    assert!((motif.width_mm - 30.0).abs() < 1e-9);
    assert!((motif.height_mm - 31.1375).abs() < 1e-9);
}

#[test]
fn assemble_calcule_l_encombrement() {
    let motif = assemble(
        "test",
        &[StitchObject::new(
            vec![
                Stitch::new(0.0, 0.0, StitchType::Run, 0),
                Stitch::new(10.0, 5.0, StitchType::Run, 0),
            ],
            0,
            "run",
        )],
        0.0,
    );
    assert!((motif.width_mm - 10.0).abs() < 1e-12);
    assert!((motif.height_mm - 5.0).abs() < 1e-12);
}
