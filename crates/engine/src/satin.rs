//! Générateur de colonne satin (spec technique §2.1), porté de `sources/engine/satin.py`.
//!
//! Deux rails appariés, un point sur chaque rail à chaque pas le long de la
//! colonne. Pas 0,40 mm ; les rails sont écartés de la compensation traction
//! (moitié de chaque côté) ; la longueur de chaque point est la largeur
//! effective après compensation.

use crate::compensation::pull_compensation_for_width;
use crate::geometry::{distance, resample_paired_rails};
use crate::model::{Point, Stitch, StitchType};

pub const SATIN_SPACING_MM: f64 = 0.40;
pub const SATIN_MIN_WIDTH_MM: f64 = 0.8;
pub const SATIN_MAX_WIDTH_MM: f64 = 5.0;

fn expand_pair(a: Point, b: Point, compensation_mm: f64) -> (Point, Point) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let norm = dx.hypot(dy);
    if norm <= 0.0 || compensation_mm == 0.0 {
        return (a, b);
    }
    let (ux, uy) = (dx / norm, dy / norm);
    let half = compensation_mm / 2.0;
    (
        (a.0 - ux * half, a.1 - uy * half),
        (b.0 + ux * half, b.1 + uy * half),
    )
}

/// Génère une colonne satin en zigzag entre deux rails.
///
/// `width_mm` est la largeur nominale ; si elle est omise, la distance moyenne
/// entre les rails appariés est utilisée.
pub fn generate_satin(
    rail_a: &[Point],
    rail_b: &[Point],
    width_mm: Option<f64>,
    spacing: f64,
    color_index: u32,
) -> Result<Vec<Stitch>, String> {
    let pairs = resample_paired_rails(rail_a, rail_b, spacing)?;
    if pairs.is_empty() {
        return Ok(Vec::new());
    }

    let width = match width_mm {
        Some(w) => w,
        None => pairs.iter().map(|(a, b)| distance(*a, *b)).sum::<f64>() / pairs.len() as f64,
    };
    if width <= 0.0 {
        return Err("la largeur de colonne doit être > 0".to_string());
    }

    let compensation = pull_compensation_for_width(width);
    let mut stitches = Vec::with_capacity(pairs.len() * 2);
    for (a, b) in pairs {
        let (a2, b2) = expand_pair(a, b, compensation);
        let length = distance(a2, b2);
        for p in [a2, b2] {
            stitches.push(Stitch {
                x: p.0,
                y: p.1,
                length,
                width,
                spacing,
                stitch_type: StitchType::Satin,
                color_index,
                pull_compensation_mm: compensation,
                ..Stitch::default()
            });
        }
    }
    Ok(stitches)
}
