//! Export PES : structure du fichier et aller-retour avec un décodeur PEC
//! indépendant (même logique que `tests/moteur/pes.py` de l'oracle).

use broderie_engine::demo::demo_motif;
use broderie_engine::model::{Motif, Stitch, StitchType};
use broderie_engine::pes::{PES_MAGIC, export_pes};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Stitch,
    Jump,
    Trim,
    ColorChange,
}

#[derive(Debug, Clone, Copy)]
struct Record {
    dx: i32,
    dy: i32,
    kind: Kind,
}

fn signed7(value: i32) -> i32 {
    if value > 63 { value - 128 } else { value }
}

fn signed12(value: i32) -> i32 {
    let value = value & 0xFFF;
    if value > 0x7FF { value - 0x1000 } else { value }
}

fn decode(data: &[u8]) -> (String, u32, u32, Vec<Record>) {
    assert!(data.starts_with(PES_MAGIC), "signature PES");
    let offset = u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
    let mut pos = offset;
    assert_eq!(&data[pos..pos + 3], b"LA:");
    pos += 3;
    let label = String::from_utf8_lossy(&data[pos..pos + 16])
        .trim_end_matches(['\0', ' '])
        .to_string();
    pos += 16;
    pos += 0x0F + 2 + 0x0C;

    let color_changes = data[pos] as usize;
    pos += 1;
    let color_count = if color_changes == 0xFF {
        0
    } else {
        color_changes + 1
    };
    pos += color_count;
    pos += 0x1D0 - color_changes;
    pos += 3 + 0x0B;

    let mut records = Vec::new();
    loop {
        assert!(pos + 1 < data.len(), "séquence PEC sans terminateur");
        let v1 = data[pos] as i32;
        let mut v2 = data[pos + 1] as i32;
        pos += 2;
        if v1 == 0xFF && v2 == 0x00 {
            break;
        }
        if v1 == 0xFE && v2 == 0xB0 {
            pos += 1;
            records.push(Record {
                dx: 0,
                dy: 0,
                kind: Kind::ColorChange,
            });
            continue;
        }

        let mut jump = false;
        let mut trim = false;
        let dx;
        if v1 & 0x80 != 0 {
            trim = v1 & 0x20 != 0;
            jump = v1 & 0x10 != 0;
            dx = signed12((v1 << 8) | v2);
            v2 = data[pos] as i32;
            pos += 1;
        } else {
            dx = signed7(v1);
        }

        let dy;
        if v2 & 0x80 != 0 {
            trim = trim || v2 & 0x20 != 0;
            jump = jump || v2 & 0x10 != 0;
            let v3 = data[pos] as i32;
            pos += 1;
            dy = signed12((v2 << 8) | v3);
        } else {
            dy = signed7(v2);
        }

        let kind = if jump {
            Kind::Jump
        } else if trim {
            Kind::Trim
        } else {
            Kind::Stitch
        };
        records.push(Record { dx, dy, kind });
    }

    (label, color_changes as u32, color_count as u32, records)
}

fn run(records: &[Record]) -> Vec<(Kind, f64, f64)> {
    let mut x = 0i32;
    let mut y = 0i32;
    let mut out = Vec::new();
    for record in records {
        if record.kind == Kind::ColorChange {
            out.push((Kind::ColorChange, x as f64 * 0.1, y as f64 * 0.1));
            continue;
        }
        if record.kind != Kind::Trim {
            x += record.dx;
            y += record.dy;
        }
        out.push((record.kind, x as f64 * 0.1, y as f64 * 0.1));
    }
    out
}

fn stitch(x: f64, y: f64, kind: StitchType, color: u32) -> Stitch {
    Stitch {
        x,
        y,
        length: 1.0,
        stitch_type: kind,
        color_index: color,
        ..Stitch::default()
    }
}

#[test]
fn demo_se_relit_avec_le_decodeur_pec() {
    let motif = demo_motif();
    let export = export_pes(&motif).expect("export pes");
    assert_eq!(export.stitches, 739);
    assert_eq!(export.color_changes, 1);
    assert_eq!(export.color_count, 2);
    assert_eq!(&export.data[..8], b"#PES0001");
    assert_eq!(
        u32::from_le_bytes(export.data[8..12].try_into().unwrap()),
        12
    );

    let (label, changes, colors, records) = decode(&export.data);
    assert_eq!(changes, 1);
    assert_eq!(colors, 2);
    assert!(label.starts_with("Motif de d"), "{label}");
    assert_eq!(&export.data[export.data.len() - 2..], &[0xFF, 0x00]);

    let decoded = run(&records);
    let sew: Vec<&(Kind, f64, f64)> = decoded
        .iter()
        .filter(|(k, _, _)| *k != Kind::ColorChange)
        .collect();
    assert_eq!(
        sew.len(),
        motif.stitches.len(),
        "un enregistrement par point"
    );

    for (index, (kind, x, y)) in sew.iter().enumerate() {
        let source = &motif.stitches[index];
        let expected = match source.stitch_type {
            StitchType::Jump => Kind::Jump,
            StitchType::Trim => Kind::Trim,
            _ => Kind::Stitch,
        };
        assert_eq!(*kind, expected, "type du point {index}");
        if *kind != Kind::Trim {
            assert!((x - source.x).abs() < 0.06, "x du point {index}");
            assert!((y - source.y).abs() < 0.06, "y du point {index}");
        }
    }
}

#[test]
fn change_de_couleur_et_coupe() {
    let motif = Motif {
        name: "deux fils".to_string(),
        stitches: vec![
            stitch(0.0, 0.0, StitchType::Run, 0),
            stitch(5.0, 0.0, StitchType::Run, 0),
            stitch(5.0, 0.0, StitchType::Trim, 0),
            stitch(5.0, 0.0, StitchType::Jump, 0),
            stitch(20.0, 0.0, StitchType::Jump, 0),
            stitch(20.0, 0.0, StitchType::Satin, 3),
            stitch(25.0, 0.0, StitchType::Satin, 3),
        ],
        width_mm: 25.0,
        height_mm: 0.0,
        area_mm2: 0.0,
        metadata_complete: true,
    };
    let export = export_pes(&motif).expect("export");
    let (_label, changes, colors, records) = decode(&export.data);
    assert_eq!(changes, 1);
    assert_eq!(colors, 2);

    let kinds: Vec<Kind> = records.iter().map(|r| r.kind).collect();
    assert_eq!(
        kinds,
        vec![
            Kind::Stitch,
            Kind::Stitch,
            Kind::Trim,
            Kind::Jump,
            Kind::Jump,
            Kind::ColorChange,
            Kind::Stitch,
            Kind::Stitch,
        ]
    );
    let positions = run(&records);
    assert!((positions[4].1 - 20.0).abs() < 1e-9);
    assert!((positions[7].1 - 25.0).abs() < 1e-9);
}

#[test]
fn les_sauts_de_plus_de_2047_unites_sont_decoupes() {
    let motif = Motif {
        name: "long saut".to_string(),
        stitches: vec![
            stitch(0.0, 0.0, StitchType::Run, 0),
            stitch(0.0, 0.0, StitchType::Jump, 0),
            stitch(300.0, 0.0, StitchType::Jump, 0),
        ],
        width_mm: 300.0,
        height_mm: 0.0,
        area_mm2: 0.0,
        metadata_complete: true,
    };
    let export = export_pes(&motif).expect("export");
    let (_label, _changes, _colors, records) = decode(&export.data);
    // 1 saut nul + 2 morceaux de 2047 et 953 unités.
    assert_eq!(records.iter().filter(|r| r.kind == Kind::Jump).count(), 3);
    let positions = run(&records);
    let last = positions.last().unwrap();
    assert!((last.1 - 300.0).abs() < 1e-9, "position finale {:?}", last);
}

#[test]
fn motif_vide_refuse() {
    let motif = Motif {
        name: "vide".to_string(),
        stitches: Vec::new(),
        width_mm: 0.0,
        height_mm: 0.0,
        area_mm2: 0.0,
        metadata_complete: true,
    };
    assert!(export_pes(&motif).is_err());
}
