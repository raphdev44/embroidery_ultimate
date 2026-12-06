//! Sous-couche simplifiée (spec technique §3), portée de `sources/engine/underlay.py`.
//!
//! Règles retenues :
//! - une sous-couche est nécessaire dès qu'une dimension dépasse 5 mm (strict) ;
//! - pour un fill, la sous-couche tatami est orientée à 90° du point de couverture ;
//! - l'edge run est la sous-couche par défaut des formes simples (rectangle),
//!   avec une marge intérieure de 0,4 mm et des points de 2 mm.

use crate::geometry::{distance, rotate};
use crate::model::{Point, Stitch, StitchType};

pub const UNDERLAY_MIN_SIZE_MM: f64 = 5.0;
pub const UNDERLAY_EDGE_MARGIN_MM: f64 = 0.4;
pub const UNDERLAY_EDGE_STITCH_MM: f64 = 2.0;
pub const UNDERLAY_FILL_SPACING_MM: f64 = 2.0;
pub const UNDERLAY_FILL_LENGTH_MM: f64 = 3.0;

/// Vrai si la plus grande dimension dépasse strictement 5 mm.
pub fn needs_underlay(width_mm: f64, height_mm: f64) -> bool {
    width_mm.max(height_mm) > UNDERLAY_MIN_SIZE_MM
}

/// Angle d'une sous-couche tatami : 90° par rapport au point de couverture.
pub fn underlay_angle(cover_angle_deg: f64) -> f64 {
    (cover_angle_deg + 90.0) % 180.0
}

/// Contour rectangulaire rentré de `margin`, fermé.
fn rect_points(width_mm: f64, height_mm: f64, margin: f64) -> Vec<Point> {
    let (left, top) = (margin, margin);
    let (right, bottom) = (width_mm - margin, height_mm - margin);
    if right <= left || bottom <= top {
        return Vec::new();
    }
    vec![
        (left, top),
        (right, top),
        (right, bottom),
        (left, bottom),
        (left, top),
    ]
}

/// Edge run : contour intérieur d'un rectangle subdivisé en points de 2 mm.
pub fn generate_edge_run_underlay(
    width_mm: f64,
    height_mm: f64,
    angle_deg: f64,
    margin: f64,
    color_index: u32,
) -> Vec<Stitch> {
    let corners = rect_points(width_mm, height_mm, margin);
    if corners.is_empty() {
        return Vec::new();
    }
    let center = (width_mm / 2.0, height_mm / 2.0);
    let corners: Vec<Point> = corners
        .iter()
        .map(|p| rotate(*p, angle_deg, center))
        .collect();

    let mut points: Vec<Point> = vec![corners[0]];
    for a in 0..corners.len() - 1 {
        let (a, b) = (corners[a], corners[a + 1]);
        let seg = distance(a, b);
        let steps = ((seg / UNDERLAY_EDGE_STITCH_MM).ceil() as usize).max(1);
        for k in 1..=steps {
            points.push(crate::geometry::lerp(a, b, k as f64 / steps as f64));
        }
    }
    if points.len() > 1 && distance(points[points.len() - 1], points[0]) < 1e-9 {
        points.pop();
    }

    let mut stitches: Vec<Stitch> = points
        .iter()
        .map(|p| {
            let mut s = Stitch::new(p.0, p.1, StitchType::Run, color_index);
            s.underlayer = true;
            s
        })
        .collect();
    let n = stitches.len();
    for i in 0..n {
        let (nx, ny) = {
            let next = &stitches[(i + 1) % n];
            (next.x, next.y)
        };
        let (x, y) = (stitches[i].x, stitches[i].y);
        stitches[i].length = distance((x, y), (nx, ny));
    }
    stitches
}
