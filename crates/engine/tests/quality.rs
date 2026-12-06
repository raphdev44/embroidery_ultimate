//! Règles T1–T11 et corrections automatiques.

use broderie_engine::correct::{add_missing_underlay, split_long_stitches};
use broderie_engine::demo::demo_motif;
use broderie_engine::model::{Motif, Stitch, StitchType};
use broderie_engine::presets::{GENERIC_DST, PFAFF_750, PFAFF_750_DELUXE};
use broderie_engine::quality::{evaluate, t4_sous_couche, t9_taille_motif, t10_longueur_machine};

fn rule_ok(motif: &Motif, id: &str) -> bool {
    evaluate(motif, &PFAFF_750)
        .results
        .iter()
        .find(|r| r.id == id)
        .map(|r| r.ok)
        .unwrap_or(false)
}

#[test]
fn les_onze_regles_sont_evaluees() {
    let report = evaluate(&demo_motif(), &PFAFF_750);
    assert_eq!(report.results.len(), 11);
    let ids: Vec<&str> = report.results.iter().map(|r| r.id).collect();
    assert_eq!(
        ids,
        vec![
            "T1", "T2", "T3", "T4", "T5", "T6", "T7", "T8", "T9", "T10", "T11"
        ]
    );
}

#[test]
fn t1_point_trop_court_et_trop_long() {
    let motif = Motif::new(
        "t1",
        vec![
            Stitch {
                x: 0.0,
                y: 0.0,
                length: 0.2,
                ..Stitch::default()
            },
            Stitch {
                x: 5.0,
                y: 0.0,
                length: 15.0,
                ..Stitch::default()
            },
        ],
    );
    let report = evaluate(&motif, &PFAFF_750);
    let t1 = report.results.iter().find(|r| r.id == "T1").unwrap();
    assert!(!t1.ok);
    assert_eq!(t1.stitch_indices, vec![0, 1]);
    assert_eq!(t1.severity, "majeur");
}

#[test]
fn t2_largeur_satin_hors_plage() {
    let motif = Motif::new(
        "t2",
        vec![Stitch {
            x: 0.0,
            y: 0.0,
            length: 2.0,
            width: 7.0,
            stitch_type: StitchType::Satin,
            ..Stitch::default()
        }],
    );
    let t2 = evaluate(&motif, &PFAFF_750)
        .results
        .into_iter()
        .find(|r| r.id == "T2")
        .unwrap();
    assert!(!t2.ok);
    assert_eq!(t2.stitch_indices, vec![0]);
}

#[test]
fn t3_densite_hors_plage() {
    let motif = Motif::new(
        "t3",
        vec![Stitch {
            x: 0.0,
            y: 0.0,
            length: 3.0,
            density: 0.75,
            spacing: 0.75,
            stitch_type: StitchType::Fill,
            underlayer: true,
            ..Stitch::default()
        }],
    );
    assert!(!rule_ok(&motif, "T3"));
}

#[test]
fn t4_sous_couche_puis_correction() {
    let motif = Motif::new(
        "t4",
        vec![
            Stitch {
                x: 0.0,
                y: 0.0,
                length: 6.0,
                width: 6.0,
                stitch_type: StitchType::Satin,
                ..Stitch::default()
            },
            Stitch {
                x: 10.0,
                y: 6.0,
                length: 6.0,
                width: 6.0,
                stitch_type: StitchType::Satin,
                ..Stitch::default()
            },
        ],
    );
    let t4 = t4_sous_couche(&motif);
    assert!(!t4.ok);
    assert_eq!(t4.stitch_indices, vec![0, 1]);

    let (corrected, added) = add_missing_underlay(&motif, &[0, 1]).expect("correction");
    assert!(added > 0);
    assert!(t4_sous_couche(&corrected).ok, "T4 doit repasser à OK");
}

#[test]
fn t5_saut_machine_trop_long() {
    let motif = Motif::new(
        "t5",
        vec![Stitch {
            x: 0.0,
            y: 0.0,
            length: 15.0,
            jump: 15.0,
            stitch_type: StitchType::Jump,
            ..Stitch::default()
        }],
    );
    assert!(!rule_ok(&motif, "T5"));
}

#[test]
fn t6_compensation_incorrecte() {
    let motif = Motif::new(
        "t6",
        vec![Stitch {
            x: 0.0,
            y: 0.0,
            length: 2.0,
            width: 2.0,
            stitch_type: StitchType::Satin,
            pull_compensation_mm: 0.0,
            ..Stitch::default()
        }],
    );
    assert!(!rule_ok(&motif, "T6"));
}

#[test]
fn t7_compteur_incoherent() {
    let motif = Motif {
        name: "t7".to_string(),
        stitches: vec![
            Stitch {
                x: 0.0,
                y: 0.0,
                length: 3.0,
                spacing: 0.38,
                density: 0.38,
                stitch_type: StitchType::Fill,
                underlayer: true,
                ..Stitch::default()
            };
            3
        ],
        width_mm: 6.0,
        height_mm: 6.0,
        area_mm2: 100.0,
        metadata_complete: true,
    };
    assert!(!rule_ok(&motif, "T7"));
}

#[test]
fn t8_trop_de_changements_de_couleur() {
    let stitches: Vec<Stitch> = (0..10)
        .map(|i| Stitch {
            x: i as f64,
            y: 0.0,
            length: 1.0,
            color_index: i % 2,
            ..Stitch::default()
        })
        .collect();
    let motif = Motif::new("t8", stitches);
    assert!(!rule_ok(&motif, "T8"));
}

#[test]
fn t9_bloque_hors_cadre_et_pas_avec_le_generique() {
    let mut motif = demo_motif();
    motif.width_mm = 400.0;
    motif.height_mm = 400.0;
    let report = evaluate(&motif, &PFAFF_750);
    let t9 = report.results.iter().find(|r| r.id == "T9").unwrap();
    assert!(!t9.ok);
    assert_eq!(t9.severity, "critique");
    assert!(report.blocking);
    assert!(report.blocking_message.is_some());

    // Cadre Deluxe plus petit : 300 mm de haut dépasse 200 mm.
    motif.width_mm = 300.0;
    motif.height_mm = 300.0;
    assert!(!t9_taille_motif(&motif, &PFAFF_750_DELUXE).ok);
    assert!(t9_taille_motif(&motif, &GENERIC_DST).ok);
}

#[test]
fn t9_non_bloquante_quand_le_motif_tient() {
    let report = evaluate(&demo_motif(), &PFAFF_750);
    assert!(!report.blocking, "la démo doit tenir dans le cadre");
}

#[test]
fn t10_point_trop_long_puis_correction() {
    let motif = Motif::new(
        "t10",
        vec![
            Stitch {
                x: 0.0,
                y: 0.0,
                length: 2.0,
                ..Stitch::default()
            },
            Stitch {
                x: 15.0,
                y: 0.0,
                length: 15.0,
                ..Stitch::default()
            },
        ],
    );
    let t10 = t10_longueur_machine(&motif, &PFAFF_750);
    assert!(!t10.ok);
    assert_eq!(t10.stitch_indices, vec![1]);

    let (corrected, added) =
        split_long_stitches(&motif, PFAFF_750.max_stitch_mm, &[1]).expect("split");
    assert_eq!(added, 3);
    assert!(t10_longueur_machine(&corrected, &PFAFF_750).ok);
    assert!(rule_ok(&corrected, "T1"));
}

#[test]
fn t11_trop_de_coupes() {
    let stitches: Vec<Stitch> = (0..12)
        .map(|_| Stitch {
            x: 0.0,
            y: 0.0,
            stitch_type: StitchType::Trim,
            ..Stitch::default()
        })
        .collect();
    let motif = Motif::new("t11", stitches);
    assert!(!rule_ok(&motif, "T11"));
}

#[test]
fn regle_non_corrigeable_message_clair() {
    // Contrat de l'API : seules T1/T10 (découpe) et T4 (sous-couche) sont
    // corrigeables ; la correction refuse les autres avec un message explicite.
    let motif = demo_motif();
    let err = add_missing_underlay(&motif, &[]).expect_err("aucun indice");
    assert!(err.contains("aucun point de couverture"));
}

#[test]
fn motifs_generes_par_presets_passent_t2_t3() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg">
        <rect x="0" y="0" width="60" height="40" fill="#ff0000"/>
        <rect x="0" y="50" width="60" height="3" fill="#00ff00"/>
    </svg>"##;
    let artwork = broderie_engine::svg::parse_svg(svg).expect("svg");
    let mut warnings = Vec::new();
    let generated = broderie_engine::assign::assign_artwork(
        &artwork.shapes,
        &broderie_engine::presets::COTON,
        &mut warnings,
    );
    let motif =
        broderie_engine::compose::assemble("presets", &generated.objects, generated.area_mm2);
    let report = evaluate(&motif, &PFAFF_750);
    assert!(
        report.results.iter().find(|r| r.id == "T2").unwrap().ok,
        "T2 doit passer"
    );
    assert!(
        report.results.iter().find(|r| r.id == "T3").unwrap().ok,
        "T3 doit passer"
    );
}
