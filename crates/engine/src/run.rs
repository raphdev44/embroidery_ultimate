//! Générateur de point de liaison (run) le long d'une polyligne.
//!
//! Chaque segment est subdivisé de sorte qu'aucun espacement ne dépasse la
//! limite demandée (2 mm par défaut), bornes initiales et finales incluses.

use crate::geometry::distance;
use crate::model::{Point, Stitch, StitchType};

/// Génère un run sur une polyligne, avec des espacements <= `max_spacing`.
pub fn generate_run(
    polyline: &[Point],
    max_spacing: f64,
    color_index: u32,
) -> Result<Vec<Stitch>, String> {
    if max_spacing <= 0.0 {
        return Err("l'espacement d'un run doit être > 0".to_string());
    }
    if polyline.len() < 2 {
        return Ok(Vec::new());
    }

    let mut points: Vec<Point> = vec![polyline[0]];
    for w in polyline.windows(2) {
        let (a, b) = (w[0], w[1]);
        let seg = distance(a, b);
        if seg <= 1e-12 {
            continue;
        }
        let steps = ((seg / max_spacing).ceil() as usize).max(1);
        for k in 1..=steps {
            points.push(crate::geometry::lerp(a, b, k as f64 / steps as f64));
        }
    }

    let mut stitches = Vec::with_capacity(points.len());
    for i in 0..points.len() {
        let length = if i + 1 < points.len() {
            distance(points[i], points[i + 1])
        } else if i > 0 {
            distance(points[i - 1], points[i])
        } else {
            0.0
        };
        stitches.push(Stitch {
            x: points[i].0,
            y: points[i].1,
            length,
            stitch_type: StitchType::Run,
            color_index,
            ..Stitch::default()
        });
    }
    Ok(stitches)
}
