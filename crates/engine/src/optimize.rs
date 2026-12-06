//! Optimisation du parcours machine d'un motif déjà généré.
//!
//! Objectif : broder le même dessin avec moins de déplacements, moins de sauts
//! inutiles et moins de coupes, donc moins de temps machine et de risque de
//! casse de fil. Trois passes, sans jamais déplacer la géométrie cousue :
//!
//! 1. **Points nuls et fusions colinéaires** — un point intermédiaire qui se
//!    trouve exactement sur le segment entre ses voisins, de même type et même
//!    couleur, est retiré tant que le point fusionné reste sous la longueur
//!    maximale de la machine **et sous le seuil T5** (2 mm) : un point de
//!    liaison plus long serait signalé comme saut non déclaré. Le tracé est
//!    identique, il y a juste moins de points.
//! 2. **Nettoyage des séparateurs** — sauts de longueur nulle supprimés, sauts
//!    consécutifs fusionnés (le dernier porte la bonne destination), coupes
//!    dupliquées ou finales supprimées.
//! 3. **Réordonnancement des objets d'une même couleur** — les objets d'un
//!    bloc de couleur sont parcourus par plus proche voisin depuis la position
//!    courante, avec un saut recalculé entre chaque objet. Aucun changement de
//!    couleur n'est déplacé et les objets contenant une coupe ne sont pas
//!    réordonnés.

use serde::Serialize;

use crate::metrics::compute_indicators;
use crate::model::{Motif, Stitch, StitchType};
use crate::sequencing::JUMP_THRESHOLD_MM;

const EPS: f64 = 1e-9;

/// Chiffres comparables avant/après optimisation.
#[derive(Debug, Clone, Serialize)]
pub struct OptimizeStats {
    pub points: usize,
    pub jumps: usize,
    pub trims: usize,
    /// Distance totale parcourue en sauts (mm).
    pub travel_mm: f64,
    pub thread_mm: f64,
    pub estimated_time_s: f64,
}

/// Détail de ce que l'optimisation a changé.
#[derive(Debug, Clone, Serialize)]
pub struct OptimizeReport {
    pub before: OptimizeStats,
    pub after: OptimizeStats,
    pub merged_stitches: usize,
    pub removed_jumps: usize,
    pub removed_trims: usize,
    pub reordered_objects: usize,
    /// Vrai si le temps estimé ou la distance de saut diminue réellement.
    pub improved: bool,
}

/// Motif optimisé + rapport.
#[derive(Debug, Clone)]
pub struct Optimized {
    pub motif: Motif,
    pub report: OptimizeReport,
}

fn travel(motif: &Motif) -> f64 {
    let mut total = 0.0;
    let mut previous: Option<(f64, f64)> = None;
    for stitch in &motif.stitches {
        if stitch.stitch_type == StitchType::Jump {
            if let Some((x, y)) = previous {
                total += (stitch.x - x).hypot(stitch.y - y);
            }
        }
        previous = Some((stitch.x, stitch.y));
    }
    total
}

fn stats(motif: &Motif) -> OptimizeStats {
    let indicators = compute_indicators(motif);
    OptimizeStats {
        points: indicators.total_points,
        jumps: indicators.jump_points,
        trims: indicators.trim_points,
        travel_mm: travel(motif),
        thread_mm: indicators.thread_mm,
        estimated_time_s: indicators.estimated_time_s,
    }
}

/// Retire les points cousus de longueur nulle et fusionne les points
/// colinéaires, dans la limite de la longueur de point machine.
fn merge_collinear(stitches: &[Stitch], max_stitch_mm: f64) -> (Vec<Stitch>, usize) {
    let mut out: Vec<Stitch> = Vec::with_capacity(stitches.len());
    let mut merged = 0usize;
    let mut pending_length = false;

    for (index, stitch) in stitches.iter().enumerate() {
        if stitch.stitch_type != StitchType::Run {
            out.push(stitch.clone());
            pending_length = false;
            continue;
        }

        if let Some(previous) = out.last() {
            if previous.stitch_type == StitchType::Run
                && (stitch.x - previous.x).hypot(stitch.y - previous.y) <= EPS
            {
                continue;
            }
        }

        if let (Some(previous), Some(next)) = (out.last(), stitches.get(index + 1)) {
            let same_kind = previous.stitch_type == StitchType::Run
                && next.stitch_type == StitchType::Run
                && previous.color_index == stitch.color_index
                && next.color_index == stitch.color_index
                && previous.underlayer == stitch.underlayer
                && next.underlayer == stitch.underlayer;
            if same_kind {
                let ax = stitch.x - previous.x;
                let ay = stitch.y - previous.y;
                let bx = next.x - stitch.x;
                let by = next.y - stitch.y;
                let cross = ax * by - ay * bx;
                let dot = ax * bx + ay * by;
                let span = (next.x - previous.x).hypot(next.y - previous.y);
                if dot > 0.0 && cross.abs() < 1e-6 && span <= max_stitch_mm + EPS {
                    merged += 1;
                    pending_length = true;
                    continue;
                }
            }
        }

        out.push(stitch.clone());
        if pending_length {
            let distance = match (out.iter().rev().nth(1), out.last()) {
                (Some(previous), Some(last)) => (last.x - previous.x).hypot(last.y - previous.y),
                _ => 0.0,
            };
            if let Some(last) = out.last_mut() {
                last.length = distance;
            }
            pending_length = false;
        }
    }
    (out, merged)
}

/// Nettoie sauts et coupes inutiles.
fn clean_separators(stitches: Vec<Stitch>) -> (Vec<Stitch>, usize, usize) {
    let mut out: Vec<Stitch> = Vec::with_capacity(stitches.len());
    let mut removed_jumps = 0usize;
    let mut removed_trims = 0usize;

    for stitch in stitches {
        match stitch.stitch_type {
            StitchType::Jump => {
                if let Some(last) = out.last() {
                    let distance = (stitch.x - last.x).hypot(stitch.y - last.y);
                    if last.stitch_type == StitchType::Jump {
                        out.pop();
                        removed_jumps += 1;
                    } else if distance <= EPS {
                        removed_jumps += 1;
                        continue;
                    }
                }
                let mut jump = stitch;
                if let Some(last) = out.last() {
                    jump.jump = (jump.x - last.x).hypot(jump.y - last.y);
                }
                out.push(jump);
            }
            StitchType::Trim => {
                let duplicate = matches!(out.last().map(|s| s.stitch_type), Some(StitchType::Trim));
                if duplicate {
                    removed_trims += 1;
                    continue;
                }
                out.push(stitch);
            }
            _ => out.push(stitch),
        }
    }

    while matches!(out.last().map(|s| s.stitch_type), Some(StitchType::Trim)) {
        out.pop();
        removed_trims += 1;
    }
    (out, removed_jumps, removed_trims)
}

/// Réordonne les objets d'un même bloc de couleur par plus proche voisin.
fn reorder_objects(stitches: Vec<Stitch>) -> (Vec<Stitch>, usize) {
    let mut out: Vec<Stitch> = Vec::with_capacity(stitches.len());
    let mut reordered_runs = 0usize;
    let mut start = 0usize;

    while start < stitches.len() {
        let color = stitches[start].color_index;
        let mut end = start;
        while end < stitches.len() && stitches[end].color_index == color {
            end += 1;
        }
        let segment = &stitches[start..end];
        start = end;

        let mut objects: Vec<Vec<Stitch>> = Vec::new();
        let mut current: Vec<Stitch> = Vec::new();
        let mut has_trim = false;
        for stitch in segment {
            match stitch.stitch_type {
                StitchType::Jump => {
                    if !current.is_empty() {
                        objects.push(std::mem::take(&mut current));
                    }
                }
                StitchType::Trim => {
                    has_trim = true;
                    if !current.is_empty() {
                        objects.push(std::mem::take(&mut current));
                    }
                }
                _ => current.push(stitch.clone()),
            }
        }
        if !current.is_empty() {
            objects.push(current);
        }

        if objects.len() < 2 || has_trim {
            out.extend_from_slice(segment);
            continue;
        }

        let mut remaining = objects;
        let mut ordered: Vec<Vec<Stitch>> = Vec::with_capacity(remaining.len());
        let mut cursor = out.last().map(|s| (s.x, s.y));
        let mut changed = false;

        while !remaining.is_empty() {
            let mut best = 0usize;
            let mut best_distance = f64::INFINITY;
            for (index, object) in remaining.iter().enumerate() {
                let distance = match cursor {
                    Some((x, y)) => (object[0].x - x).hypot(object[0].y - y),
                    None => 0.0,
                };
                if distance < best_distance - 1e-12 {
                    best_distance = distance;
                    best = index;
                }
            }
            if best != 0 {
                changed = true;
            }
            let object = remaining.remove(best);
            cursor = object.last().map(|s| (s.x, s.y));
            ordered.push(object);
        }

        if !changed {
            // Aucun gain : on garde le bloc tel quel pour ne pas insérer de
            // saut là où le tracé était déjà continu (ex. reprise de fil).
            out.extend_from_slice(segment);
            continue;
        }
        reordered_runs += 1;

        for object in ordered {
            let entry = (object[0].x, object[0].y);
            if let Some((x, y)) = out.last().map(|s| (s.x, s.y)) {
                let distance = (entry.0 - x).hypot(entry.1 - y);
                if distance > EPS {
                    let mut jump = Stitch::new(entry.0, entry.1, StitchType::Jump, color);
                    jump.jump = distance;
                    jump.length = distance;
                    out.push(jump);
                }
            }
            out.extend(object);
        }
    }

    (out, reordered_runs)
}

/// Optimise un motif pour une longueur de point maximale donnée.
pub fn optimize(motif: &Motif, max_stitch_mm: f64) -> Optimized {
    let before = stats(motif);
    // Un point de liaison plus long que le seuil T5 serait compté comme un saut
    // non déclaré par le contrôle qualité : on ne fusionne donc jamais au-delà.
    let merge_limit = max_stitch_mm.min(JUMP_THRESHOLD_MM - 1e-6);
    let (stitches, merged_stitches) = merge_collinear(&motif.stitches, merge_limit);
    let (stitches, removed_jumps, removed_trims) = clean_separators(stitches);
    let (stitches, reordered_objects) = reorder_objects(stitches);

    let mut optimized = motif.clone();
    optimized.stitches = stitches;
    optimized.recompute_bounds();

    let after = stats(&optimized);
    let improved = after.estimated_time_s < before.estimated_time_s - 1e-6
        || after.travel_mm < before.travel_mm - 1e-6;

    Optimized {
        motif: optimized,
        report: OptimizeReport {
            before,
            after,
            merged_stitches,
            removed_jumps,
            removed_trims,
            reordered_objects,
            improved,
        },
    }
}
