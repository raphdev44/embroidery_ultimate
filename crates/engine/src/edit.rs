//! Édition d'un motif déjà brodé : translation, rotation, miroir, échelle et
//! suppression d'une couleur.
//!
//! L'échelle multiplie aussi la largeur satin, l'espacement et la densité, puis
//! recalcule la compensation de traction : la relation surface / nombre de points
//! reste cohérente pour le contrôle T7. Les contrôles T2/T3 signalent ensuite,
//! honnêtement, une valeur sortie de la plage brodable.

use serde::Deserialize;

use crate::compensation::pull_compensation_for_width;
use crate::geometry::{bounds, rotate};
use crate::model::{Motif, Point, StitchType, is_underlay_fill};

/// Opération d'édition demandée par l'atelier.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum EditOp {
    Translate { dx: f64, dy: f64 },
    Rotate { deg: f64 },
    Scale { factor: f64 },
    Mirror { axis: String },
    DeleteColor { color_index: u32 },
}

fn bounds_center(motif: &Motif) -> Point {
    let points: Vec<Point> = motif.stitches.iter().map(|s| (s.x, s.y)).collect();
    let (min_x, min_y, max_x, max_y) = bounds(&points);
    ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0)
}

fn absorb_scale(motif: &mut Motif, factor: f64) {
    let center = bounds_center(motif);
    for stitch in motif.stitches.iter_mut() {
        stitch.x = center.0 + (stitch.x - center.0) * factor;
        stitch.y = center.1 + (stitch.y - center.1) * factor;
        stitch.length *= factor;
        stitch.jump *= factor;
        stitch.spacing *= factor;
        stitch.density *= factor;
        if stitch.width > 0.0 {
            stitch.width *= factor;
            stitch.pull_compensation_mm = pull_compensation_for_width(stitch.width);
        }
    }
    motif.area_mm2 *= factor * factor;
}

/// Applique une opération et renvoie le motif édité avec le nombre de points
/// concernés.
pub fn edit_motif(motif: &Motif, op: &EditOp) -> Result<(Motif, usize), String> {
    if motif.stitches.is_empty() {
        return Err("Aucun motif à éditer : générez ou composez d'abord un motif.".to_string());
    }

    let mut result = motif.clone();
    let changed;

    match op {
        EditOp::Translate { dx, dy } => {
            if !dx.is_finite() || !dy.is_finite() {
                return Err("Déplacement invalide.".to_string());
            }
            for stitch in result.stitches.iter_mut() {
                stitch.x += dx;
                stitch.y += dy;
            }
            changed = result.stitches.len();
        }
        EditOp::Rotate { deg } => {
            if !deg.is_finite() {
                return Err("Angle de rotation invalide.".to_string());
            }
            let center = bounds_center(&result);
            for stitch in result.stitches.iter_mut() {
                let (x, y) = rotate((stitch.x, stitch.y), *deg, center);
                stitch.x = x;
                stitch.y = y;
            }
            changed = result.stitches.len();
        }
        EditOp::Scale { factor } => {
            if !factor.is_finite() || !(0.1..=10.0).contains(factor) {
                return Err("Échelle invalide : choisissez un facteur entre 0,1 et 10.".to_string());
            }
            absorb_scale(&mut result, *factor);
            changed = result.stitches.len();
        }
        EditOp::Mirror { axis } => {
            let center = bounds_center(&result);
            let normalized = axis.trim().to_ascii_lowercase();
            let horizontal = matches!(normalized.as_str(), "x" | "h" | "horizontal");
            let vertical = matches!(normalized.as_str(), "y" | "v" | "vertical");
            if !horizontal && !vertical {
                return Err(
                    "Axe de miroir inconnu : utilisez « x » (gauche-droite) ou « y » (haut-bas)."
                        .to_string(),
                );
            }
            for stitch in result.stitches.iter_mut() {
                if horizontal {
                    stitch.x = 2.0 * center.0 - stitch.x;
                }
                if vertical {
                    stitch.y = 2.0 * center.1 - stitch.y;
                }
            }
            changed = result.stitches.len();
        }
        EditOp::DeleteColor { color_index } => {
            let before = result.stitches.len();
            result
                .stitches
                .retain(|stitch| stitch.color_index != *color_index);
            if result.stitches.len() == before {
                return Err(format!(
                    "Aucune couture avec la couleur {} : rien à supprimer.",
                    color_index + 1
                ));
            }
            for stitch in result.stitches.iter_mut() {
                if stitch.color_index > *color_index {
                    stitch.color_index -= 1;
                }
            }
            let area: f64 = result
                .stitches
                .iter()
                .filter(|s| {
                    s.stitch_type == StitchType::Fill && s.spacing > 0.0 && !is_underlay_fill(s)
                })
                .map(|s| s.length * s.spacing)
                .sum();
            result.area_mm2 = area;
            changed = before - result.stitches.len();
        }
    }

    result.recompute_bounds();
    Ok((result, changed))
}
