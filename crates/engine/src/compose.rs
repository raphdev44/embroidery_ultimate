//! Assemblage d'un motif à partir d'objets ordonnancés.

use crate::model::{Motif, StitchObject};
use crate::sequencing::{JUMP_THRESHOLD_MM, sequence_objects, sequence_ordered};

/// Ordonnance les objets puis calcule l'encombrement du motif.
pub fn assemble_motif(
    name: impl Into<String>,
    objects: &[StitchObject],
    area_mm2: f64,
    jump_threshold: f64,
    optimize: bool,
) -> Motif {
    let stitches = sequence_objects(objects, jump_threshold, optimize);
    let mut motif = Motif {
        name: name.into(),
        stitches,
        area_mm2,
        ..Motif::default()
    };
    motif.recompute_bounds();
    motif
}

/// Variante avec les réglages par défaut (seuil 2 mm, optimisation active).
pub fn assemble(name: impl Into<String>, objects: &[StitchObject], area_mm2: f64) -> Motif {
    assemble_motif(name, objects, area_mm2, JUMP_THRESHOLD_MM, true)
}

/// Assemble des objets déjà ordonnés par passes (bitmap v2) sans les regrouper.
pub fn assemble_sequenced(
    name: impl Into<String>,
    objects: &[StitchObject],
    area_mm2: f64,
) -> Motif {
    let stitches = sequence_ordered(objects, JUMP_THRESHOLD_MM);
    let mut motif = Motif {
        name: name.into(),
        stitches,
        area_mm2,
        ..Motif::default()
    };
    motif.recompute_bounds();
    motif
}
