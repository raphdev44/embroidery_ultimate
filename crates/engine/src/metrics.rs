//! Indicateurs chiffrés d'un motif.
//!
//! Formules (identiques à `tests/moteur/metrics.py`) :
//! - fil par couleur = longueur réelle cousue × **1,4** (ratio fil/point) ;
//! - temps estimé = (points réels + sauts) / **1 050** points/min × 60
//!   + **4 s** par coupe + **20 s** par changement de couleur ;
//! - densité = points réels / surface de l'encombrement (cm²).

use serde::Serialize;

use crate::model::{Motif, StitchType, is_underlay_fill};

pub const MACHINE_SPM: f64 = 1050.0;
pub const TRIM_OVERHEAD_S: f64 = 4.0;
pub const COLOR_CHANGE_OVERHEAD_S: f64 = 20.0;
pub const THREAD_CONSUMPTION_FACTOR: f64 = 1.4;

/// Fil consommé pour une couleur.
#[derive(Debug, Clone, Serialize)]
pub struct ColorIndicators {
    pub color_index: u32,
    pub label: String,
    pub stitch_count: usize,
    pub length_mm: f64,
    pub thread_mm: f64,
}

/// Indicateurs affichés par l'interface.
#[derive(Debug, Clone, Serialize)]
pub struct Indicators {
    pub total_points: usize,
    pub run_points: usize,
    pub satin_points: usize,
    pub fill_points: usize,
    pub zigzag_points: usize,
    pub jump_points: usize,
    pub trim_points: usize,
    pub underlay_points: usize,
    pub color_count: usize,
    pub color_changes: usize,
    pub real_stitch_count: usize,
    pub total_stitch_length_mm: f64,
    pub thread_mm: f64,
    pub estimated_time_s: f64,
    pub estimated_time_min: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub density_per_cm2: f64,
    pub colors: Vec<ColorIndicators>,
}

fn real_type(t: StitchType) -> bool {
    matches!(
        t,
        StitchType::Run | StitchType::Satin | StitchType::Fill | StitchType::Zigzag
    )
}

/// Calcule les indicateurs du motif.
pub fn compute_indicators(motif: &Motif) -> Indicators {
    let mut run_points = 0usize;
    let mut satin_points = 0usize;
    let mut fill_points = 0usize;
    let mut zigzag_points = 0usize;
    let mut jump_points = 0usize;
    let mut trim_points = 0usize;
    let mut underlay_points = 0usize;
    let mut real_stitch_count = 0usize;
    let mut total_length = 0.0f64;
    let mut color_changes = 0usize;

    // Ordre d'apparition des couleurs (comme l'oracle).
    let mut colors: Vec<(u32, usize, f64)> = Vec::new();
    let mut previous_color: Option<u32> = None;
    let mut previous_point: Option<(f64, f64)> = None;

    for s in &motif.stitches {
        if let Some(prev) = previous_color {
            if prev != s.color_index {
                color_changes += 1;
            }
        }
        previous_color = Some(s.color_index);

        match colors.iter_mut().find(|(c, _, _)| *c == s.color_index) {
            Some(entry) => entry.1 += 1,
            None => colors.push((s.color_index, 1, 0.0)),
        }

        match s.stitch_type {
            StitchType::Run => run_points += 1,
            StitchType::Satin => satin_points += 1,
            StitchType::Fill => fill_points += 1,
            StitchType::Zigzag => zigzag_points += 1,
            StitchType::Jump => jump_points += 1,
            StitchType::Trim => trim_points += 1,
        }

        if s.underlayer && (s.stitch_type == StitchType::Run || is_underlay_fill(s)) {
            underlay_points += 1;
        }

        if real_type(s.stitch_type) {
            real_stitch_count += 1;
            let mut length = s.length;
            if length <= 0.0 {
                if let Some(prev) = previous_point {
                    length = (s.x - prev.0).hypot(s.y - prev.1);
                }
            }
            let clamped = length.max(0.0);
            total_length += clamped;
            if let Some(entry) = colors.iter_mut().find(|(c, _, _)| *c == s.color_index) {
                entry.2 += clamped;
            }
        }
        previous_point = Some((s.x, s.y));
    }

    let bounding_area_cm2 = (motif.width_mm * motif.height_mm) / 100.0;
    let density_per_cm2 = if bounding_area_cm2 > 0.0 {
        real_stitch_count as f64 / bounding_area_cm2
    } else {
        0.0
    };

    let estimated_time_s = (real_stitch_count + jump_points) as f64 / MACHINE_SPM * 60.0
        + trim_points as f64 * TRIM_OVERHEAD_S
        + color_changes as f64 * COLOR_CHANGE_OVERHEAD_S;

    let color_indicators = colors
        .iter()
        .enumerate()
        .map(|(position, (index, count, length))| ColorIndicators {
            color_index: *index,
            label: format!("Fil {}", position + 1),
            stitch_count: *count,
            length_mm: *length,
            thread_mm: *length * THREAD_CONSUMPTION_FACTOR,
        })
        .collect();

    Indicators {
        total_points: motif.stitches.len(),
        run_points,
        satin_points,
        fill_points,
        zigzag_points,
        jump_points,
        trim_points,
        underlay_points,
        color_count: colors.len(),
        color_changes,
        real_stitch_count,
        total_stitch_length_mm: total_length,
        thread_mm: total_length * THREAD_CONSUMPTION_FACTOR,
        estimated_time_s,
        estimated_time_min: estimated_time_s / 60.0,
        width_mm: motif.width_mm,
        height_mm: motif.height_mm,
        density_per_cm2,
        colors: color_indicators,
    }
}
