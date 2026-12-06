//! Corrections automatiques du motif.
//!
//! Deux corrections sont automatisables :
//! - **point trop long** (T1/T10) : le segment est découpé en sous-points dont
//!   la longueur respecte la limite machine ;
//! - **sous-couche manquante** (T4) : un edge run est déduit de l'emprise des
//!   points signalés.
//!
//! Limitation documentée de la seconde : l'emprise est une boîte alignée sur
//! les axes, sans tenir compte d'une forme concave ni d'un angle.

use crate::geometry::bounds;
use crate::model::{Motif, Stitch, StitchType};
use crate::underlay::{UNDERLAY_EDGE_MARGIN_MM, generate_edge_run_underlay};

/// Découpe les points signalés trop longs pour la machine.
///
/// Renvoie le motif corrigé et le nombre de points créés.
pub fn split_long_stitches(
    motif: &Motif,
    max_stitch_mm: f64,
    indices: &[usize],
) -> Result<(Motif, usize), String> {
    if max_stitch_mm <= 0.1 {
        return Err("limite de longueur de point invalide".to_string());
    }
    let mut corrected: Vec<Stitch> = Vec::with_capacity(motif.stitches.len());
    let mut added = 0usize;
    let mut previous: Option<(f64, f64)> = None;

    for (i, stitch) in motif.stitches.iter().enumerate() {
        let concerned = indices.contains(&i) && stitch.length > max_stitch_mm;
        if !concerned {
            corrected.push(stitch.clone());
            previous = Some((stitch.x, stitch.y));
            continue;
        }

        let from = previous.unwrap_or((stitch.x, stitch.y));
        let dx = stitch.x - from.0;
        let dy = stitch.y - from.1;
        let distance = dx.hypot(dy);
        if distance <= max_stitch_mm || distance <= 1e-9 {
            corrected.push(stitch.clone());
            previous = Some((stitch.x, stitch.y));
            continue;
        }

        let steps = (distance / max_stitch_mm).ceil().max(1.0) as usize;
        let step_len = distance / steps as f64;
        for k in 1..=steps {
            let t = k as f64 / steps as f64;
            let mut new_stitch = stitch.clone();
            new_stitch.x = from.0 + dx * t;
            new_stitch.y = from.1 + dy * t;
            new_stitch.length = step_len;
            if stitch.stitch_type == StitchType::Jump {
                new_stitch.jump = step_len;
            }
            corrected.push(new_stitch);
            added += 1;
        }
        previous = Some((stitch.x, stitch.y));
    }

    let mut result = motif.clone();
    result.stitches = corrected;
    result.recompute_bounds();
    Ok((result, added))
}

/// Ajoute un edge run déduit de l'emprise des points de couverture signalés,
/// et marque ces points comme sous-couchés.
///
/// Renvoie le motif corrigé et le nombre de points de sous-couche ajoutés.
pub fn add_missing_underlay(motif: &Motif, indices: &[usize]) -> Result<(Motif, usize), String> {
    let mut selected: Vec<(f64, f64)> = Vec::new();
    let mut color_index = 0u32;
    let mut insert_at: Option<usize> = None;

    for (i, stitch) in motif.stitches.iter().enumerate() {
        if indices.contains(&i) && stitch.stitch_type.is_covering() && !stitch.underlayer {
            selected.push((stitch.x, stitch.y));
            color_index = stitch.color_index;
            insert_at.get_or_insert(i);
        }
    }

    if selected.is_empty() || insert_at.is_none() {
        return Err(
            "aucun point de couverture sans sous-couche parmi les indices fournis".to_string(),
        );
    }

    let (min_x, min_y, max_x, max_y) = bounds(&selected);
    let width = max_x - min_x;
    let height = max_y - min_y;
    if width <= 0.0 || height <= 0.0 {
        return Err("emprise trop petite pour déduire une sous-couche".to_string());
    }

    let mut underlay =
        generate_edge_run_underlay(width, height, 0.0, UNDERLAY_EDGE_MARGIN_MM, color_index);
    if underlay.is_empty() {
        return Err("emprise trop petite pour une sous-couche (marge de 0,4 mm)".to_string());
    }
    for stitch in &mut underlay {
        stitch.x += min_x;
        stitch.y += min_y;
    }
    let added = underlay.len();

    let mut stitches = motif.stitches.clone();
    let position = insert_at.unwrap();
    for stitch in &mut stitches {
        if stitch.stitch_type.is_covering()
            && stitch.x >= min_x
            && stitch.x <= max_x
            && stitch.y >= min_y
            && stitch.y <= max_y
        {
            stitch.underlayer = true;
        }
    }
    for (offset, stitch) in underlay.into_iter().enumerate() {
        stitches.insert(position + offset, stitch);
    }

    let mut result = motif.clone();
    result.stitches = stitches;
    result.recompute_bounds();
    Ok((result, added))
}
