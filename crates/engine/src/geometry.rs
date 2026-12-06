//! Géométrie 2D minimale, portée à l'identique de `sources/engine/geometry.py`.

use crate::model::Point;

/// Distance euclidienne entre deux points (mm).
pub fn distance(a: Point, b: Point) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

pub fn lerp(a: Point, b: Point, t: f64) -> Point {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// Longueur cumulée d'une polyligne.
pub fn polyline_length(points: &[Point]) -> f64 {
    points.windows(2).map(|w| distance(w[0], w[1])).sum()
}

/// Rotation d'un point autour d'une origine (degrés).
pub fn rotate(point: Point, angle_deg: f64, origin: Point) -> Point {
    if angle_deg == 0.0 {
        return point;
    }
    let rad = angle_deg.to_radians();
    let (c, s) = (rad.cos(), rad.sin());
    let dx = point.0 - origin.0;
    let dy = point.1 - origin.1;
    (origin.0 + dx * c - dy * s, origin.1 + dx * s + dy * c)
}

/// Ré-échantillonne deux rails appariés à pas constant le long du rail A.
///
/// Les deux polylignes doivent avoir le même nombre de sommets. Le nombre de
/// couples vaut `floor(longueur / pas) + 1` (bornes incluses), plus la borne
/// finale si le reste dépasse 1e-6 mm : portage littéral de l'oracle.
pub fn resample_paired_rails(
    rail_a: &[Point],
    rail_b: &[Point],
    spacing: f64,
) -> Result<Vec<(Point, Point)>, String> {
    if spacing <= 0.0 {
        return Err("le pas d'échantillonnage doit être > 0".to_string());
    }
    if rail_a.len() != rail_b.len() || rail_a.len() < 2 {
        return Err("les rails doivent être deux polylignes de même taille (>= 2)".to_string());
    }

    let mut cumulative = Vec::with_capacity(rail_a.len());
    cumulative.push(0.0);
    for i in 0..rail_a.len() - 1 {
        let last = *cumulative.last().unwrap();
        cumulative.push(last + distance(rail_a[i], rail_a[i + 1]));
    }
    let total = *cumulative.last().unwrap();
    if total <= 0.0 {
        return Ok(vec![(rail_a[0], rail_b[0])]);
    }

    let n = (total / spacing + 1e-9).floor() as i64;
    let mut targets: Vec<f64> = (0..=n).map(|i| (i as f64 * spacing).min(total)).collect();
    if total - targets.last().copied().unwrap() > 1e-6 {
        targets.push(total);
    }

    let mut pairs = Vec::with_capacity(targets.len());
    let mut seg = 0usize;
    for s in targets {
        while seg < cumulative.len() - 2 && cumulative[seg + 1] < s {
            seg += 1;
        }
        let seg_len = cumulative[seg + 1] - cumulative[seg];
        let mut t = if seg_len <= 0.0 {
            0.0
        } else {
            (s - cumulative[seg]) / seg_len
        };
        t = t.clamp(0.0, 1.0);
        pairs.push((
            lerp(rail_a[seg], rail_a[seg + 1], t),
            lerp(rail_b[seg], rail_b[seg + 1], t),
        ));
    }
    Ok(pairs)
}

/// Boîte englobante d'une liste de points.
pub fn bounds(points: &[Point]) -> (f64, f64, f64, f64) {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for p in points {
        min_x = min_x.min(p.0);
        min_y = min_y.min(p.1);
        max_x = max_x.max(p.0);
        max_y = max_y.max(p.1);
    }
    (min_x, min_y, max_x, max_y)
}

/// Vrai si le point est à l'intérieur du polygone (règle pair-impair).
pub fn point_in_polygon(point: Point, polygon: &[Point]) -> bool {
    let mut inside = false;
    let n = polygon.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = polygon[i];
        let (xj, yj) = polygon[j];
        if (yi > point.1) != (yj > point.1) {
            let x = xi + (point.1 - yi) / (yj - yi) * (xj - xi);
            if point.0 < x {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}
