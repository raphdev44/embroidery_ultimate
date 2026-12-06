//! Motif de démonstration, identique à l'historique du projet :
//! satin 30 mm (rails (0,0)-(30,0) et (0,3)-(30,3), largeur 3 mm, couleur 0),
//! puis fill 30 × 20 décalé de y = +11 (couleur 1, sous-couche edge).
//! Résultat attendu : 739 points = 152 satin + 536 fill + 50 sous-couche + 1 jump.

use crate::compose::assemble;
use crate::fill::{UnderlayMode, generate_fill};
use crate::model::{Motif, StitchObject};
use crate::satin::generate_satin;

/// Construit le motif de démonstration (739 points).
pub fn demo_motif() -> Motif {
    let satin = generate_satin(
        &[(0.0, 0.0), (30.0, 0.0)],
        &[(0.0, 3.0), (30.0, 3.0)],
        Some(3.0),
        0.40,
        0,
    )
    .expect("satin de démonstration valide");

    let mut fill = generate_fill(30.0, 20.0, 0.0, 3.0, 0.40, 1, UnderlayMode::Edge)
        .expect("fill de démonstration valide");
    for stitch in &mut fill {
        stitch.y += 11.0;
    }

    assemble(
        "Motif de démonstration",
        &[
            StitchObject::new(satin, 0, "satin"),
            StitchObject::new(fill, 1, "fill"),
        ],
        30.0 * 20.0,
    )
}
