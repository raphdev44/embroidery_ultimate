//! Parité DST octet-pour-octet avec les fichiers générés par l'oracle Python.

use broderie_engine::compose::assemble;
use broderie_engine::dst::{
    DST_HEADER_SIZE, FLAG_COLOR_CHANGE, FLAG_END, decode_record, export_dst, header_field,
};
use broderie_engine::fill::{UnderlayMode, generate_fill};
use broderie_engine::model::{Motif, Stitch, StitchObject, StitchType};
use broderie_engine::satin::generate_satin;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("fixture {path} illisible : {e}"))
}

fn demo_named(name: &str) -> Motif {
    let satin = generate_satin(
        &[(0.0, 0.0), (30.0, 0.0)],
        &[(0.0, 3.0), (30.0, 3.0)],
        Some(3.0),
        0.40,
        0,
    )
    .expect("satin");
    let mut fill = generate_fill(30.0, 20.0, 0.0, 3.0, 0.40, 1, UnderlayMode::Edge).expect("fill");
    for stitch in &mut fill {
        stitch.y += 11.0;
    }
    assemble(
        name,
        &[
            StitchObject::new(satin, 0, "satin"),
            StitchObject::new(fill, 1, "fill"),
        ],
        600.0,
    )
}

fn mini(coords: &[(f64, f64)], jump: bool) -> Motif {
    let mut stitches = Vec::new();
    for (i, (x, y)) in coords.iter().enumerate() {
        let kind = if i == 0 {
            StitchType::Run
        } else if jump {
            StitchType::Jump
        } else {
            StitchType::Run
        };
        let mut stitch = Stitch::new(*x, *y, kind, 0);
        if jump && i > 0 {
            stitch.jump = 30.0;
        }
        stitches.push(stitch);
    }
    Motif::new("mini", stitches)
}

#[test]
fn demo_dst_octet_pour_octet() {
    let export = export_dst(&demo_named("demo")).expect("export");
    assert_eq!(export.data, fixture("demo.dst"));
    assert_eq!(export.records, 743);
    assert_eq!(export.data.len(), 2741);
    assert_eq!(header_field(&export.data, "ST:").as_deref(), Some("742"));
    assert_eq!(header_field(&export.data, "CO:").as_deref(), Some("1"));
    assert_eq!(export.color_changes, 1);
    assert_eq!(export.stitch_count, 739);
}

#[test]
fn mini_2_points_3_enregistrements_521_octets() {
    let export = export_dst(&mini(&[(0.0, 0.0), (10.0, 5.0)], false)).expect("export");
    assert_eq!(export.data, fixture("mini2.dst"));
    assert_eq!(export.records, 3);
    assert_eq!(export.data.len(), 521);
    assert_eq!(header_field(&export.data, "ST:").as_deref(), Some("2"));
}

#[test]
fn grand_saut_30mm_5_enregistrements_527_octets() {
    let export = export_dst(&mini(&[(0.0, 0.0), (30.0, 0.0)], true)).expect("export");
    assert_eq!(export.data, fixture("jump30.dst"));
    assert_eq!(export.records, 5);
    assert_eq!(export.data.len(), 527);
}

#[test]
fn entete_de_512_octets_et_fin() {
    let export = export_dst(&mini(&[(0.0, 0.0), (10.0, 5.0)], false)).expect("export");
    assert_eq!(export.data.len() - DST_HEADER_SIZE, 3 * export.records);
    assert!(export.data.starts_with(b"LA:"));
    let body = &export.data[DST_HEADER_SIZE..];
    let flags: Vec<u8> = body
        .chunks_exact(3)
        .map(|c| decode_record(c).expect("décodable").2)
        .collect();
    assert_eq!(flags.last().copied(), Some(FLAG_END));
}

#[test]
fn changement_de_couleur_compte() {
    let motif = Motif::new(
        "couleurs",
        vec![
            Stitch::new(0.0, 0.0, StitchType::Run, 0),
            Stitch::new(5.0, 0.0, StitchType::Run, 1),
        ],
    );
    let export = export_dst(&motif).expect("export");
    assert_eq!(export.color_changes, 1);
    let flags: Vec<u8> = export.data[DST_HEADER_SIZE..]
        .chunks_exact(3)
        .map(|c| decode_record(c).expect("décodable").2)
        .collect();
    assert_eq!(flags.iter().filter(|f| **f == FLAG_COLOR_CHANGE).count(), 1);
}

#[test]
fn coordinates_survivent_a_l_aller_retour() {
    let coords = [(0.0, 0.0), (10.0, 5.0), (-3.0, 2.0), (12.1, -6.0)];
    let stitches: Vec<Stitch> = coords
        .iter()
        .map(|(x, y)| Stitch::new(*x, *y, StitchType::Run, 0))
        .collect();
    let export = export_dst(&Motif::new("trait", stitches)).expect("export");
    let mut x = 0i32;
    let mut y = 0i32;
    let mut positions = Vec::new();
    for chunk in export.data[DST_HEADER_SIZE..].chunks_exact(3) {
        let (dx, dy, flag) = decode_record(chunk).expect("décodable");
        if flag == FLAG_END {
            break;
        }
        x += dx;
        y += dy;
        positions.push((x, y));
    }
    let expected: Vec<(i32, i32)> = coords
        .iter()
        .map(|(px, py)| ((px * 10.0).round() as i32, (py * 10.0).round() as i32))
        .collect();
    for point in &expected {
        assert!(positions.contains(point), "point {point:?} absent");
    }
    assert_eq!(positions.last().copied(), expected.last().copied());
}
