//! Moteur de numérisation historique : segmentation bitmap v2 et affectation
//! vectorielle v1.
//!
//! C'est l'implémentation livrée par défaut ; elle conserve à l'identique le
//! pipeline et les messages d'erreur de `/api/generate`.

use crate::assign::assign_artwork;
use crate::assign_bitmap::{assign_bitmap, enforce_stitch_invariant};
use crate::bitmap::parse_bitmap;
use crate::compose::{assemble, assemble_sequenced};
use crate::svg::parse_svg;

use super::{DigitizeError, DigitizeRequest, Digitized, Digitizer, DigitizerInfo};

/// Identifiant du moteur classique (`DIGITIZER=classique`, champ `digitizer`).
pub const CLASSIC_DIGITIZER_ID: &str = "classique";

const UNSUPPORTED_FORMAT: &str =
    "Format d'artwork non reconnu : importez un SVG ou une image PNG/JPEG.";

/// Pipeline livré : SVG → affectation v1 ; PNG/JPEG → segmentation v2.
pub struct ClassicDigitizer;

impl Digitizer for ClassicDigitizer {
    fn info(&self) -> DigitizerInfo {
        DigitizerInfo {
            id: CLASSIC_DIGITIZER_ID,
            name: "Moteur classique (bitmap v3)",
            description: "Segmentation CIELAB avec mode zones/lignes, squelette et \
                          épaisseur locale, satin, tatami à sauts explicites, \
                          puis affectation des formes SVG.",
        }
    }

    fn digitize(&self, request: &DigitizeRequest<'_>) -> Result<Digitized, DigitizeError> {
        if sniff_image(request.bytes).is_some() {
            return digitize_bitmap(request);
        }

        let text = std::str::from_utf8(request.bytes)
            .map_err(|_| DigitizeError::new(UNSUPPORTED_FORMAT))?;
        if !text.trim_start().starts_with('<') {
            return Err(DigitizeError::new(UNSUPPORTED_FORMAT));
        }
        digitize_svg(text, request)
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

fn digitize_bitmap(request: &DigitizeRequest<'_>) -> Result<Digitized, DigitizeError> {
    let bitmap = parse_bitmap(request.bytes, request.bitmap_options).map_err(DigitizeError::new)?;
    let mut warnings = bitmap.warnings.clone();
    if bitmap.components.is_empty() {
        return Err(DigitizeError::new(
            "Aucune zone exploitable dans cette image : essayez une image plus contrastée.",
        ));
    }

    let generated = assign_bitmap(
        &bitmap,
        request.fabric,
        &mut warnings,
        request.bitmap_options.satin_limit_mm,
    );
    if generated.objects.is_empty() {
        return Err(DigitizeError::new(
            "Les zones de cette image sont trop petites ou vides pour être brodées.",
        ));
    }

    // Les objets sont déjà ordonnés par passes (satin → fill → contour) :
    // on conserve cet ordre et on n'ajoute que les connecteurs.
    let mut motif = assemble_sequenced("Artwork importé", &generated.objects, generated.area_mm2);
    if motif.stitches.is_empty() {
        return Err(DigitizeError::new(
            "La génération n'a produit aucun point : essayez une image plus simple.",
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
        warnings: generated.warnings,
        source: "bitmap",
    })
}

fn digitize_svg(text: &str, request: &DigitizeRequest<'_>) -> Result<Digitized, DigitizeError> {
    let svg = parse_svg(text).map_err(DigitizeError::new)?;
    let mut warnings = svg.warnings.clone();
    if svg.shapes.is_empty() {
        return Err(DigitizeError::new(
            "Aucune forme exploitable dans ce SVG : vérifiez qu'il contient des tracés vectoriels.",
        ));
    }

    let generated = assign_artwork(&svg.shapes, request.fabric, &mut warnings);
    if generated.objects.is_empty() {
        return Err(DigitizeError::new(
            "Les formes de cet artwork sont trop petites ou vides pour être brodées.",
        ));
    }

    let motif = assemble("Artwork importé", &generated.objects, generated.area_mm2);
    if motif.stitches.is_empty() {
        return Err(DigitizeError::new(
            "La génération n'a produit aucun point : essayez un artwork plus simple.",
        ));
    }

    Ok(Digitized {
        motif,
        assignment: generated.assignment,
        warnings: generated.warnings,
        source: "svg",
    })
}
