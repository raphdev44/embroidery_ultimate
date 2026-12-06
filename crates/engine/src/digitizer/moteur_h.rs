//! Moteur alternatif « Moteur H », branché à côté du moteur classique.
//!
//! Il applique une auto-digitalisation par surfaces : les surfaces reçoivent un
//! tatami avec bordure satin, les bandes une colonne satin, les traits un run,
//! avec sous-couches et compensation des générateurs existants. Le moteur
//! classique reste disponible et par défaut.

use crate::assign_bitmap::enforce_stitch_invariant;
use crate::bitmap::parse_bitmap;
use crate::compose::assemble_sequenced;
use crate::moteur_h::assign_moteur_h;

use super::{
    ClassicDigitizer, DigitizeError, DigitizeRequest, Digitized, Digitizer, DigitizerInfo,
};

/// Identifiant du moteur alternatif (`DIGITIZER=moteur-h`, champ `digitizer`).
pub const MOTEUR_H_DIGITIZER_ID: &str = "moteur-h";

/// Auto-digitalisation de type Moteur H : tatami + bordures satin.
pub struct MoteurHDigitizer;

impl Digitizer for MoteurHDigitizer {
    fn info(&self) -> DigitizerInfo {
        DigitizerInfo {
            id: MOTEUR_H_DIGITIZER_ID,
            name: "Moteur H",
            description: "Auto-digitalisation par surfaces : tatami à 45°, bordures \
                          satin, sous-couches médianes, trous et contours traités, \
                          colonnes satin pour les bandes.",
        }
    }

    fn digitize(&self, request: &DigitizeRequest<'_>) -> Result<Digitized, DigitizeError> {
        if sniff_image(request.bytes).is_none() {
            // Le SVG garde le pipeline vectoriel partagé : le moteur alternatif
            // est spécialisé dans les images raster.
            return ClassicDigitizer.digitize(request);
        }

        let bitmap =
            parse_bitmap(request.bytes, request.bitmap_options).map_err(DigitizeError::new)?;
        if bitmap.components.is_empty() {
            return Err(DigitizeError::new(
                "Aucune zone exploitable dans cette image : essayez une image plus contrastée.",
            ));
        }
        let mut warnings = bitmap.warnings.clone();
        let generated = assign_moteur_h(
            &bitmap,
            request.fabric,
            &mut warnings,
            request.bitmap_options.satin_limit_mm,
        );
        warnings.extend(generated.warnings.iter().cloned());
        if generated.objects.is_empty() {
            return Err(DigitizeError::new(
                "Le moteur H n'a produit aucune zone brodable : essayez une image plus grande ou moins fine.",
            ));
        }

        let mut motif =
            assemble_sequenced("Artwork importé", &generated.objects, generated.area_mm2);
        if motif.stitches.is_empty() {
            return Err(DigitizeError::new(
                "Le moteur H n'a produit aucun point : essayez une image plus simple.",
            ));
        }
        enforce_stitch_invariant(
            &mut motif.stitches,
            request.machine.max_stitch_mm,
            request.bitmap_options.satin_limit_mm,
        )
        .map_err(DigitizeError::new)?;
        motif.recompute_bounds();

        Ok(Digitized {
            motif,
            assignment: generated.assignment,
            warnings,
            source: "bitmap",
        })
    }
}

fn sniff_image(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        return Some("PNG");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("JPEG");
    }
    None
}
